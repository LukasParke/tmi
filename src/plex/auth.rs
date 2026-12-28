//! Signing in without typing a password: Plex shows a code, the browser confirms it.

use super::{Plex, identity};
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::time::Duration;

/// A request to plex.tv.
///
/// The generated client can't be used for these: it accepts only what the API
/// description allows, and plex.tv answers a new code with 201 where that says
/// 200, and sends `newRegistration: null` where it says true or false.
fn cloud(method: reqwest::Method, path: &str, token: Option<&str>, client_id: &str) -> reqwest::RequestBuilder {
    let me = identity(client_id);
    let mut r = reqwest::Client::new()
        .request(method, format!("https://plex.tv/api/v2/{path}"))
        .timeout(Duration::from_secs(15))
        .header("Accept", "application/json");
    for (name, value) in [
        ("X-Plex-Client-Identifier", me.client_identifier),
        ("X-Plex-Product", me.product),
        ("X-Plex-Version", me.version),
        ("X-Plex-Platform", me.platform),
        ("X-Plex-Device", me.device),
        ("X-Plex-Device-Name", me.device_name),
        ("X-Plex-Token", token.map(String::from)),
    ] {
        if let Some(v) = value {
            r = r.header(name, v);
        }
    }
    r
}

async fn answer<T: serde::de::DeserializeOwned>(r: reqwest::RequestBuilder) -> Result<T> {
    let r = r
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.without_url())
        .context("plex.tv can't be reached")?;
    let body = r.bytes().await.map_err(|e| e.without_url())?;
    serde_json::from_slice(&body).context("plex.tv sent something unexpected")
}

#[derive(Clone, Debug, Deserialize)]
pub struct Pin {
    pub id: i64,
    /// Four characters to type at plex.tv/link.
    pub code: String,
}

impl Pin {
    pub fn url(&self) -> String {
        format!("https://plex.tv/link/?pin={}", self.code)
    }
}

pub async fn new_pin(client_id: &str) -> Result<Pin> {
    answer(cloud(reqwest::Method::POST, "pins", None, client_id)).await
}

/// The account token, once somebody has confirmed the code.
pub async fn check_pin(pin: &Pin, client_id: &str) -> Result<Option<String>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Reply {
        auth_token: Option<String>,
    }
    let r: Reply = answer(cloud(reqwest::Method::GET, &format!("pins/{}", pin.id), None, client_id)).await?;
    Ok(r.auth_token.filter(|t| !t.is_empty()))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Server {
    pub name: String,
    pub owned: bool,
    pub owner: String,
    pub token: String,
    /// Best first: on this network, then direct, then through Plex's relay.
    pub addresses: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Device {
    name: String,
    provides: Option<String>,
    owned: Option<bool>,
    source_title: Option<String>,
    access_token: Option<String>,
    https_required: Option<bool>,
    #[serde(default)]
    connections: Vec<Connection>,
}

#[derive(Deserialize)]
struct Connection {
    uri: String,
    address: String,
    port: Option<u16>,
    local: Option<bool>,
    relay: Option<bool>,
    #[serde(rename = "IPv6")]
    v6: Option<bool>,
}

pub async fn servers(token: &str, client_id: &str) -> Result<Vec<Server>> {
    let path = "resources?includeHttps=1&includeRelay=1";
    Ok(order(answer(cloud(reqwest::Method::GET, path, Some(token), client_id)).await?))
}

/// The servers among an account's devices, its own first.
fn order(devices: Vec<Device>) -> Vec<Server> {
    let mut servers: Vec<Server> = devices
        .into_iter()
        .filter(|d| d.provides.as_deref().unwrap_or_default().split(',').any(|p| p == "server"))
        .filter_map(|d| {
            let mut found: Vec<(u8, String)> = vec![];
            for c in &d.connections {
                let local = c.local == Some(true);
                found.push((
                    if c.relay == Some(true) {
                        4
                    } else if local {
                        0
                    } else {
                        2
                    },
                    c.uri.clone(),
                ));
                // Some routers block Plex's certificate names at home; the plain address still works.
                if local && d.https_required != Some(true) && c.v6 != Some(true) {
                    found.push((1, format!("http://{}:{}", c.address, c.port.unwrap_or(32400))));
                }
            }
            found.sort_by_key(|(rank, _)| *rank);
            Some(Server {
                name: d.name,
                owned: d.owned == Some(true),
                owner: d.source_title.unwrap_or_default(),
                token: d.access_token?,
                addresses: found.into_iter().map(|(_, uri)| uri).collect(),
            })
        })
        .collect();
    servers.sort_by_key(|s| (!s.owned, s.name.to_lowercase()));
    servers
}

/// Try all addresses at once and take the best one that answers.
pub async fn reach(server: &Server, client_id: &str) -> Result<(Plex, String)> {
    let mut tries = tokio::task::JoinSet::new();
    for (rank, uri) in server.addresses.iter().cloned().enumerate() {
        let (token, id) = (server.token.clone(), client_id.to_string());
        tries.spawn(async move {
            // A short head start for the better addresses.
            tokio::time::sleep(Duration::from_millis(120 * rank as u64)).await;
            tokio::time::timeout(Duration::from_secs(8), Plex::connect(&uri, &token, &id)).await
        });
    }
    while let Some(done) = tries.join_next().await {
        if let Ok(Ok(Ok(found))) = done {
            return Ok(found);
        }
    }
    bail!("{} doesn't answer at any of its addresses", server.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servers_come_with_their_best_address_first() {
        let sent = r#"[
            {"name": "Phone", "provides": "controller", "owned": true, "accessToken": null, "connections": []},
            {"name": "Attic", "provides": "server", "owned": false, "sourceTitle": "robin", "accessToken": "b", "httpsRequired": true,
             "connections": [{"uri": "https://b.plex.direct:32400", "address": "10.0.0.9", "port": 32400, "local": true, "relay": false, "IPv6": false}]},
            {"name": "Living Room", "provides": "client,server", "owned": true, "sourceTitle": null, "accessToken": "a", "httpsRequired": false,
             "connections": [
                {"uri": "https://relay:8443", "address": "relay", "port": 8443, "local": false, "relay": true, "IPv6": false},
                {"uri": "https://away:32400", "address": "away", "port": 32400, "local": false, "relay": false, "IPv6": false},
                {"uri": "https://home:32400", "address": "10.0.0.2", "port": 32400, "local": true, "relay": false, "IPv6": false}]}
        ]"#;
        let s = order(serde_json::from_str(sent).unwrap());
        assert_eq!(
            s.iter().map(|s| (s.name.as_str(), s.owner.as_str())).collect::<Vec<_>>(),
            [("Living Room", ""), ("Attic", "robin")]
        );
        assert_eq!(
            s[0].addresses,
            ["https://home:32400", "http://10.0.0.2:32400", "https://away:32400", "https://relay:8443"]
        );
        assert_eq!(s[1].addresses, ["https://b.plex.direct:32400"]);
    }

    /// `cargo test pin -- --ignored` asks plex.tv for a code that nobody will enter.
    #[tokio::test]
    #[ignore = "talks to plex.tv"]
    async fn a_pin_waits_to_be_confirmed() {
        let id = "tmi-test-0f3c5a7e";
        let pin = new_pin(id).await.unwrap();
        assert_eq!(pin.code.len(), 4);
        assert_eq!(check_pin(&pin, id).await.unwrap(), None);
    }
}
