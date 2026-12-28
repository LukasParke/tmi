//! Audio that is still arriving. A download fills a buffer; readers wait for the
//! bytes they need, and a seek moves the download to where they are missing.

use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;
use symphonia::core::io::MediaSource;

/// Carry on with the running request when the gap ahead is this small.
const NEAR: u64 = 768 * 1024;
const TRIES: u32 = 6;

#[derive(Default)]
struct State {
    data: Vec<u8>,
    /// Byte ranges that have arrived: sorted, never touching.
    have: Vec<(u64, u64)>,
    len: Option<u64>,
    want: u64,
    done: bool,
    closed: bool,
    interrupted: bool,
    error: Option<String>,
}

impl State {
    fn end_of(&self, pos: u64) -> Option<u64> {
        self.have.iter().find(|(a, b)| *a <= pos && pos < *b).map(|(_, b)| *b)
    }

    fn insert(&mut self, a: u64, b: u64) {
        let (mut a, mut b) = (a, b);
        self.have.retain(|(x, y)| {
            let touches = *x <= b && a <= *y;
            if touches {
                a = a.min(*x);
                b = b.max(*y);
            }
            !touches
        });
        let at = self.have.partition_point(|(x, _)| *x < a);
        self.have.insert(at, (a, b));
    }

    /// Where to download next: at the reader first, then whatever is left.
    fn next_gap(&self) -> Option<u64> {
        let len = self.len?;
        let from = self.end_of(self.want).unwrap_or(self.want);
        if from < len {
            return Some(from);
        }
        let first = self.end_of(0).unwrap_or(0);
        (first < len).then_some(first)
    }
}

pub struct Stream {
    state: Mutex<State>,
    news: Condvar,
}

/// Asks for the bytes from an offset on.
pub type Request = Box<dyn Fn(u64) -> reqwest::RequestBuilder + Send + Sync>;

impl Stream {
    pub fn open(rt: &tokio::runtime::Handle, request: Request) -> Arc<Self> {
        let me = Arc::new(Self { state: Mutex::default(), news: Condvar::new() });
        rt.spawn(download(me.clone(), request));
        me
    }

    /// A file that has arrived already.
    #[cfg(test)]
    pub fn of_bytes(data: Vec<u8>) -> Arc<Self> {
        let n = data.len() as u64;
        let state = State { data, have: vec![(0, n)], len: Some(n), done: true, ..Default::default() };
        Arc::new(Self { state: Mutex::new(state), news: Condvar::new() })
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Stop downloading and wake every reader with an error.
    pub fn close(&self) {
        self.lock().closed = true;
        self.news.notify_all();
    }

    /// Wake a waiting reader once, so its thread can look at something else.
    pub fn interrupt(&self) {
        self.lock().interrupted = true;
        self.news.notify_all();
    }

    pub fn clear_interrupt(&self) -> bool {
        std::mem::take(&mut self.lock().interrupted)
    }

    /// Everything is here.
    pub fn complete(&self) -> bool {
        self.lock().done
    }

    pub fn is_closed(&self) -> bool {
        self.lock().closed
    }

    pub fn error(&self) -> Option<String> {
        self.lock().error.clone()
    }

    /// The share that has arrived, for the seek bar.
    pub fn progress(&self) -> f32 {
        let s = self.lock();
        let have: u64 = s.have.iter().map(|(a, b)| b - a).sum();
        match s.len {
            Some(n) if n > 0 => have as f32 / n as f32,
            _ if s.done => 1.0,
            _ => 0.0,
        }
    }

    /// Where to try again after a failure, or `None` to give up.
    fn retry_from(&self, failures: u32, error: String) -> Option<Option<u64>> {
        let mut s = self.lock();
        if s.closed {
            return None;
        }
        if failures >= TRIES {
            s.error = Some(error);
            drop(s);
            self.news.notify_all();
            return None;
        }
        Some(s.next_gap())
    }

    pub fn reader(self: &Arc<Self>, patient: bool) -> Reader {
        Reader { stream: self.clone(), pos: 0, patient }
    }
}

async fn download(stream: Arc<Stream>, request: Request) {
    let mut failures = 0;
    let mut from = 0;
    loop {
        match fetch(&stream, &request, from, &mut failures).await {
            Ok(Some(next)) => from = next,
            Ok(None) => return,
            Err(e) => {
                failures += 1;
                match stream.retry_from(failures, e) {
                    Some(gap) => from = gap.unwrap_or(from),
                    None => return,
                }
                tokio::time::sleep(Duration::from_millis(150 << failures)).await;
            }
        }
    }
}

/// One request. Returns where the next one starts, or `None` when all is done.
async fn fetch(stream: &Stream, request: &Request, from: u64, failures: &mut u32) -> Result<Option<u64>, String> {
    let mut resp = request(from).send().await.map_err(|e| e.without_url().to_string())?;
    let status = resp.status();
    if !status.is_success() {
        return Err(format!("the server answered with HTTP {}", status.as_u16()));
    }
    let ranged = status.as_u16() == 206;
    if from > 0 && !ranged {
        return Err("the server can't start in the middle".into());
    }
    {
        let mut s = stream.lock();
        // A converted stream has no length, and what it announces isn't final.
        let whole = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok()?.rsplit('/').next()?.parse::<u64>().ok())
            .or(if from == 0 { resp.content_length() } else { None });
        if s.len.is_none() {
            s.len = whole;
            s.data.reserve_exact(whole.unwrap_or(1 << 22) as usize);
        }
    }
    let mut pos = from;
    loop {
        let chunk = resp.chunk().await.map_err(|e| e.without_url().to_string())?;
        let mut s = stream.lock();
        if s.closed {
            return Ok(None);
        }
        let Some(chunk) = chunk else {
            match s.len {
                Some(len) if pos < len => return Err("the connection closed early".into()),
                None => s.len = Some(pos),
                _ => {}
            }
            let next = s.next_gap();
            s.done = next.is_none();
            drop(s);
            stream.news.notify_all();
            return Ok(next);
        };
        *failures = 0;
        let end = pos + chunk.len() as u64;
        if s.data.len() < end as usize {
            s.data.resize(end as usize, 0);
        }
        s.data[pos as usize..end as usize].copy_from_slice(&chunk);
        s.insert(pos, end);
        pos = end;
        let next = s.next_gap();
        if s.len.is_some() && next.is_none() {
            s.done = true;
            drop(s);
            stream.news.notify_all();
            return Ok(None);
        }
        drop(s);
        stream.news.notify_all();
        // Leave when the reader went elsewhere, or when the rest is already here.
        if let Some(gap) = next
            && (gap < pos || gap > pos + NEAR)
        {
            return Ok(Some(gap));
        }
    }
}

pub struct Reader {
    stream: Arc<Stream>,
    pos: u64,
    /// Ignores interrupts: for work beside playback.
    patient: bool,
}

impl Read for Reader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut s = self.stream.lock();
        loop {
            if s.closed {
                return Err(io::Error::other("closed"));
            }
            if let Some(end) = s.end_of(self.pos) {
                let n = buf.len().min((end - self.pos) as usize);
                let at = self.pos as usize;
                buf[..n].copy_from_slice(&s.data[at..at + n]);
                self.pos += n as u64;
                if !self.patient {
                    s.want = self.pos;
                }
                return Ok(n);
            }
            if s.done || s.len.is_some_and(|l| self.pos >= l) {
                return Ok(0);
            }
            if let Some(e) = &s.error {
                return Err(io::Error::other(e.clone()));
            }
            if s.interrupted && !self.patient {
                return Err(io::Error::other("interrupted"));
            }
            if !self.patient {
                s.want = self.pos;
            }
            s = self.stream.news.wait_timeout(s, Duration::from_millis(500)).unwrap_or_else(|e| e.into_inner()).0;
        }
    }
}

impl Seek for Reader {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let len = self.stream.lock().len;
        let pos = match to {
            SeekFrom::Start(p) => p as i64,
            SeekFrom::Current(d) => self.pos as i64 + d,
            SeekFrom::End(d) => {
                len.ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, "the length isn't known yet"))? as i64 + d
            }
        };
        self.pos = u64::try_from(pos).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
        Ok(self.pos)
    }
}

impl MediaSource for Reader {
    fn is_seekable(&self) -> bool {
        // Wait for the first answer: it says how long the file is.
        let mut s = self.stream.lock();
        while s.len.is_none() && s.have.is_empty() && s.error.is_none() && !s.closed && !s.interrupted {
            s = self.stream.news.wait_timeout(s, Duration::from_millis(500)).unwrap_or_else(|e| e.into_inner()).0;
        }
        s.len.is_some()
    }

    fn byte_len(&self) -> Option<u64> {
        self.stream.lock().len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_join_up() {
        let mut s = State { len: Some(100), ..Default::default() };
        s.insert(0, 10);
        s.insert(50, 60);
        assert_eq!(s.next_gap(), Some(10));
        s.want = 55;
        assert_eq!(s.next_gap(), Some(60));
        s.insert(60, 100);
        assert_eq!(s.have, [(0, 10), (50, 100)]);
        assert_eq!(s.next_gap(), Some(10), "goes back for the hole");
        s.insert(8, 50);
        assert_eq!(s.have, [(0, 100)]);
        assert_eq!(s.next_gap(), None);
    }
}
