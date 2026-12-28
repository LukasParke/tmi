//! Starts the transcoder and returns the corresponding streaming resource document.
//! OpenAPI operation: startTranscodeSession. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct StartTranscodeSession {
    /// Type of transcode media. Sent in the path as &#96;transcodeType&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/10
    pub transcode_type:crate::models::TranscodeTypeParameter,
    /// Transcode session UUID. Sent as the query parameter &#96;transcodeSessionId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/11
    pub transcode_session_id:std::option::Option<crate::models::TranscodeSessionIdParameter>,
    /// Indicates how incompatible advanced subtitles (such as ass/ssa) should be included: * 'burn' - Burn incompatible advanced text subtitles into the video stream * 'text' - Transcode incompatible advanced text subtitles to a compatible text format, even if some markup is lost. Sent as the query parameter &#96;advancedSubtitles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/12
    pub advanced_subtitles:std::option::Option<crate::models::AdvancedSubtitlesParameter>,
    /// Client platform (some clients send this in addition to headers). Sent as the query parameter &#96;platform&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/13
    pub platform:std::option::Option<crate::models::StartTranscodeSessionQueryPlatform>,
    /// Extension. Sent in the path as &#96;extension&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/14
    pub extension:crate::models::StartTranscodeSessionPathExtension,
    /// Percentage of original audio loudness to use when transcoding (100 is equivalent to original volume, 50 is half, 200 is double, etc). Sent as the query parameter &#96;audioBoost&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/15
    pub audio_boost:std::option::Option<crate::models::StartTranscodeSessionQueryAudioBoost>,
    /// Target video number of audio channels. Sent as the query parameter &#96;audioChannelCount&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/16
    pub audio_channel_count:std::option::Option<crate::models::StartTranscodeSessionQueryAudioChannelCount>,
    /// Indicates the client supports ABR. Sent as the query parameter &#96;autoAdjustQuality&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/17
    pub auto_adjust_quality:std::option::Option<crate::models::StartTranscodeSessionQueryAutoAdjustQuality>,
    /// Indicates if the server should adjust subtitles based on Voice Activity Data. Sent as the query parameter &#96;autoAdjustSubtitle&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/18
    pub auto_adjust_subtitle:std::option::Option<crate::models::StartTranscodeSessionQueryAutoAdjustSubtitle>,
    /// Indicates the client supports direct playing the indicated content. Sent as the query parameter &#96;directPlay&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/19
    pub direct_play:std::option::Option<crate::models::StartTranscodeSessionQueryDirectPlay>,
    /// Indicates the client supports direct streaming the video of the indicated content. Sent as the query parameter &#96;directStream&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/20
    pub direct_stream:std::option::Option<crate::models::StartTranscodeSessionQueryDirectStream>,
    /// Indicates the client supports direct streaming the audio of the indicated content. Sent as the query parameter &#96;directStreamAudio&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/21
    pub direct_stream_audio:std::option::Option<crate::models::StartTranscodeSessionQueryDirectStreamAudio>,
    /// Indicates if resolution should be adjusted for orientation. Sent as the query parameter &#96;disableResolutionRotation&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/22
    pub disable_resolution_rotation:std::option::Option<crate::models::StartTranscodeSessionQueryDisableResolutionRotation>,
    /// Ignore client profiles when determining if direct play is possible. Only has an effect when directPlay=1 and both mediaIndex and partIndex are specified and neither are -1. Sent as the query parameter &#96;hasMDE&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/23
    pub has_mde:std::option::Option<crate::models::StartTranscodeSessionQueryHasMde>,
    /// Network type of the client, can be used to help determine target bitrate. Sent as the query parameter &#96;location&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/24
    pub location:std::option::Option<crate::models::StartTranscodeSessionQueryLocation>,
    /// Buffer size used in playback (in KB). Clients should specify a lower bound if not known exactly. This value could make the difference between transcoding and direct play on bandwidth constrained networks. Sent as the query parameter &#96;mediaBufferSize&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/25
    pub media_buffer_size:std::option::Option<crate::models::StartTranscodeSessionQueryMediaBufferSize>,
    /// Index of the media to transcode. -1 or not specified indicates let the server choose. Sent as the query parameter &#96;mediaIndex&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/26
    pub media_index:std::option::Option<crate::models::StartTranscodeSessionQueryMediaIndex>,
    /// Target bitrate for audio only files (in kbps, used to transcode). Sent as the query parameter &#96;musicBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/27
    pub music_bitrate:std::option::Option<crate::models::StartTranscodeSessionQueryMusicBitrate>,
    /// Offset from the start of the media (in seconds). Sent as the query parameter &#96;offset&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/28
    pub offset:std::option::Option<crate::models::StartTranscodeSessionQueryOffset>,
    /// Index of the part to transcode. -1 or not specified indicates the server should join parts together in a transcode. Sent as the query parameter &#96;partIndex&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/29
    pub part_index:std::option::Option<crate::models::StartTranscodeSessionQueryPartIndex>,
    /// Internal PMS path of the media to transcode. Sent as the query parameter &#96;path&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/30
    pub path:std::option::Option<crate::models::StartTranscodeSessionQueryPath>,
    /// Maximum bitrate (in kbps) to use in ABR. Sent as the query parameter &#96;peakBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/31
    pub peak_bitrate:std::option::Option<crate::models::StartTranscodeSessionQueryPeakBitrate>,
    /// Target photo resolution. Sent as the query parameter &#96;photoResolution&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/32
    pub photo_resolution:std::option::Option<crate::models::StartTranscodeSessionQueryPhotoResolution>,
    /// Indicates the network streaming protocol to be used for the transcode session: * 'http' - include the file in the http response such as MKV streaming * 'hls' - hls stream (RFC 8216) * 'dash' - dash stream (ISO/IEC 23009-1:2022). Sent as the query parameter &#96;protocol&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/33
    pub protocol:std::option::Option<crate::models::StartTranscodeSessionQueryProtocol>,
    /// Number of seconds to include in each transcoded segment. Sent as the query parameter &#96;secondsPerSegment&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/34
    pub seconds_per_segment:std::option::Option<crate::models::StartTranscodeSessionQuerySecondsPerSegment>,
    /// Percentage of original subtitle size to use when burning subtitles (100 is equivalent to original size, 50 is half, ect). Sent as the query parameter &#96;subtitleSize&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/35
    pub subtitle_size:std::option::Option<crate::models::StartTranscodeSessionQuerySubtitleSize>,
    /// Indicates how subtitles should be included: * 'auto' - Compute the appropriate subtitle setting automatically * 'burn' - Burn the selected subtitle; auto if no selected subtitle * 'none' - Ignore all subtitle streams * 'sidecar' - The selected subtitle should be provided as a sidecar * 'embedded' - The selected subtitle should be provided as an embedded stream * 'segmented' - The selected subtitle should be provided as a segmented stream. Sent as the query parameter &#96;subtitles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/36
    pub subtitles:std::option::Option<crate::models::StartTranscodeSessionQuerySubtitles>,
    /// Client-side maximum video bitrate cap in kbps. Sent as the query parameter &#96;maxVideoBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/37
    pub max_video_bitrate:std::option::Option<crate::models::StartTranscodeSessionQueryMaxVideoBitrate>,
    /// Cap resolution string (e.g. 1920x1080). Sent as the query parameter &#96;videoResolution&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/38
    pub video_resolution:std::option::Option<crate::models::StartTranscodeSessionQueryVideoResolution>,
    /// Copy timestamps instead of re-encoding them. Sent as the query parameter &#96;copyts&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/39
    pub copyts:std::option::Option<crate::models::StartTranscodeSessionQueryCopyts>,
    /// Target video bitrate (in kbps). Sent as the query parameter &#96;videoBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/40
    pub video_bitrate:std::option::Option<crate::models::StartTranscodeSessionQueryVideoBitrate>,
    /// Target photo quality. Sent as the query parameter &#96;videoQuality&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/41
    pub video_quality:std::option::Option<crate::models::StartTranscodeSessionQueryVideoQuality>,
    /// See &#91;Profile Augmentations&#93;(#section/API-Info/Profile-Augmentations) . Sent as the header &#96;X-Plex-Client-Profile-Extra&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/42
    pub x_plex_client_profile_extra:std::option::Option<crate::models::StartTranscodeSessionHeaderXPlexClientProfileExtra>,
    /// Which built in Client Profile to use in the decision. Generally should only be used to specify the Generic profile. Sent as the header &#96;X-Plex-Client-Profile-Name&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/43
    pub x_plex_client_profile_name:std::option::Option<crate::models::StartTranscodeSessionHeaderXPlexClientProfileName>,
    /// Unique per client playback session. Used if a client can playback multiple items at a time (such as a browser with multiple tabs). Sent as the header &#96;X-Plex-Session-Identifier&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/44
    pub x_plex_session_identifier:std::option::Option<crate::models::StartTranscodeSessionHeaderXPlexSessionIdentifier>,
}
impl StartTranscodeSession {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(transcode_type:crate::models::TranscodeTypeParameter,extension:crate::models::StartTranscodeSessionPathExtension)->Self { Self{transcode_type:transcode_type,transcode_session_id:std::option::Option::None,advanced_subtitles:std::option::Option::None,platform:std::option::Option::None,extension:extension,audio_boost:std::option::Option::None,audio_channel_count:std::option::Option::None,auto_adjust_quality:std::option::Option::None,auto_adjust_subtitle:std::option::Option::None,direct_play:std::option::Option::None,direct_stream:std::option::Option::None,direct_stream_audio:std::option::Option::None,disable_resolution_rotation:std::option::Option::None,has_mde:std::option::Option::None,location:std::option::Option::None,media_buffer_size:std::option::Option::None,media_index:std::option::Option::None,music_bitrate:std::option::Option::None,offset:std::option::Option::None,part_index:std::option::Option::None,path:std::option::Option::None,peak_bitrate:std::option::Option::None,photo_resolution:std::option::Option::None,protocol:std::option::Option::None,seconds_per_segment:std::option::Option::None,subtitle_size:std::option::Option::None,subtitles:std::option::Option::None,max_video_bitrate:std::option::Option::None,video_resolution:std::option::Option::None,copyts:std::option::Option::None,video_bitrate:std::option::Option::None,video_quality:std::option::Option::None,x_plex_client_profile_extra:std::option::Option::None,x_plex_client_profile_name:std::option::Option::None,x_plex_session_identifier:std::option::Option::None,} }
    #[must_use]
    pub fn with_transcode_session_id(mut self,value:crate::models::TranscodeSessionIdParameter)->Self{self.transcode_session_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_advanced_subtitles(mut self,value:crate::models::AdvancedSubtitlesParameter)->Self{self.advanced_subtitles=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_platform(mut self,value:crate::models::StartTranscodeSessionQueryPlatform)->Self{self.platform=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_audio_boost(mut self,value:crate::models::StartTranscodeSessionQueryAudioBoost)->Self{self.audio_boost=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_audio_channel_count(mut self,value:crate::models::StartTranscodeSessionQueryAudioChannelCount)->Self{self.audio_channel_count=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_auto_adjust_quality(mut self,value:crate::models::StartTranscodeSessionQueryAutoAdjustQuality)->Self{self.auto_adjust_quality=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_auto_adjust_subtitle(mut self,value:crate::models::StartTranscodeSessionQueryAutoAdjustSubtitle)->Self{self.auto_adjust_subtitle=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_direct_play(mut self,value:crate::models::StartTranscodeSessionQueryDirectPlay)->Self{self.direct_play=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_direct_stream(mut self,value:crate::models::StartTranscodeSessionQueryDirectStream)->Self{self.direct_stream=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_direct_stream_audio(mut self,value:crate::models::StartTranscodeSessionQueryDirectStreamAudio)->Self{self.direct_stream_audio=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_disable_resolution_rotation(mut self,value:crate::models::StartTranscodeSessionQueryDisableResolutionRotation)->Self{self.disable_resolution_rotation=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_has_mde(mut self,value:crate::models::StartTranscodeSessionQueryHasMde)->Self{self.has_mde=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_location(mut self,value:crate::models::StartTranscodeSessionQueryLocation)->Self{self.location=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_media_buffer_size(mut self,value:crate::models::StartTranscodeSessionQueryMediaBufferSize)->Self{self.media_buffer_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_media_index(mut self,value:crate::models::StartTranscodeSessionQueryMediaIndex)->Self{self.media_index=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_music_bitrate(mut self,value:crate::models::StartTranscodeSessionQueryMusicBitrate)->Self{self.music_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_offset(mut self,value:crate::models::StartTranscodeSessionQueryOffset)->Self{self.offset=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_part_index(mut self,value:crate::models::StartTranscodeSessionQueryPartIndex)->Self{self.part_index=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_path(mut self,value:crate::models::StartTranscodeSessionQueryPath)->Self{self.path=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_peak_bitrate(mut self,value:crate::models::StartTranscodeSessionQueryPeakBitrate)->Self{self.peak_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_photo_resolution(mut self,value:crate::models::StartTranscodeSessionQueryPhotoResolution)->Self{self.photo_resolution=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_protocol(mut self,value:crate::models::StartTranscodeSessionQueryProtocol)->Self{self.protocol=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_seconds_per_segment(mut self,value:crate::models::StartTranscodeSessionQuerySecondsPerSegment)->Self{self.seconds_per_segment=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_subtitle_size(mut self,value:crate::models::StartTranscodeSessionQuerySubtitleSize)->Self{self.subtitle_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_subtitles(mut self,value:crate::models::StartTranscodeSessionQuerySubtitles)->Self{self.subtitles=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_max_video_bitrate(mut self,value:crate::models::StartTranscodeSessionQueryMaxVideoBitrate)->Self{self.max_video_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_video_resolution(mut self,value:crate::models::StartTranscodeSessionQueryVideoResolution)->Self{self.video_resolution=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_copyts(mut self,value:crate::models::StartTranscodeSessionQueryCopyts)->Self{self.copyts=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_video_bitrate(mut self,value:crate::models::StartTranscodeSessionQueryVideoBitrate)->Self{self.video_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_video_quality(mut self,value:crate::models::StartTranscodeSessionQueryVideoQuality)->Self{self.video_quality=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_client_profile_extra(mut self,value:crate::models::StartTranscodeSessionHeaderXPlexClientProfileExtra)->Self{self.x_plex_client_profile_extra=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_client_profile_name(mut self,value:crate::models::StartTranscodeSessionHeaderXPlexClientProfileName)->Self{self.x_plex_client_profile_name=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_session_identifier(mut self,value:crate::models::StartTranscodeSessionHeaderXPlexSessionIdentifier)->Self{self.x_plex_session_identifier=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum StartTranscodeSessionSuccess {
    /// HTTP 200 application/vnd.apple.mpegurl. [`crate::models::StartTranscodeSessionResponse200ApplicationVndAppleMpegurl`]. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200
    Status200ApplicationVndAppleMpegurl(crate::http::ApiResponse<crate::models::StartTranscodeSessionResponse200ApplicationVndAppleMpegurl,()>),
    /// HTTP 200 text/html. [`crate::models::StartTranscodeSessionResponse200TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200
    Status200TextHtml(crate::http::ApiResponse<crate::models::StartTranscodeSessionResponse200TextHtml,()>),
    /// HTTP 200 video/x-matroska. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200
    Status200VideoXMatroska(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum StartTranscodeSessionApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 403 text/html. [`crate::models::Response403TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/403
    Status403(crate::http::ApiResponse<crate::models::Response403TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl std::fmt::Display for StartTranscodeSessionApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /{transcodeType}/:/transcode/universal/start.{extension}",response.status),Self::Status403(response)=>write!(f,"{}: the server answered with HTTP {}","GET /{transcodeType}/:/transcode/universal/start.{extension}",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","GET /{transcodeType}/:/transcode/universal/start.{extension}",response.status),}}}
impl StartTranscodeSessionApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status403(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for StartTranscodeSessionApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum StartTranscodeSessionError{Api(std::boxed::Box<StartTranscodeSessionApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for StartTranscodeSessionError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl StartTranscodeSessionError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for StartTranscodeSessionError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for StartTranscodeSessionError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"startTranscodeSession",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get" } },method:"GET",path_template:"/{transcodeType}/:/transcode/universal/start.{extension}",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"transcodeType",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"transcodeSessionId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"advancedSubtitles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"platform",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"extension",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/14" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"audioBoost",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"audioChannelCount",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"autoAdjustQuality",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"autoAdjustSubtitle",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"directPlay",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"directStream",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"directStreamAudio",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"disableResolutionRotation",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"hasMDE",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"location",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/24" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"mediaBufferSize",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/25" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"mediaIndex",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/26" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"musicBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/27" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"offset",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/28" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Number),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"partIndex",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/29" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"path",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/30" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"peakBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/31" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"photoResolution",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/32" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"protocol",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/33" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"secondsPerSegment",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/34" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"subtitleSize",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/35" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"subtitles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/36" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"maxVideoBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/37" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"videoResolution",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/38" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"copyts",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/39" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"videoBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/40" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"videoQuality",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/41" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"X-Plex-Client-Profile-Extra",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/42" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::None}},crate::http::Parameter {name:"X-Plex-Client-Profile-Name",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/43" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::None}},crate::http::Parameter {name:"X-Plex-Session-Identifier",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/44" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::None}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200/content/application~1vnd.apple.mpegurl" },declared:"application/vnd.apple.mpegurl",range:crate::http::MediaRange::Concrete("application","vnd.apple.mpegurl"),parameters:&[],kind:crate::http::MediaKind::Text},crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text},crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200/content/video~1x-matroska" },declared:"video/x-matroska",range:crate::http::MediaRange::Concrete("video","x-matroska"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/403" },status:crate::http::Status::Exact(403),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/403/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/vnd.apple.mpegurl, text/html, video/x-matroska",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute startTranscodeSession once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::start_transcode_session as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::StartTranscodeSession)->std::result::Result<operation::StartTranscodeSessionSuccess,operation::StartTranscodeSessionError> {
///     client.start_transcode_session(input).await
/// }
/// ```
pub async fn start_transcode_session<T:crate::http::Transport>(client:&crate::http::Client<T>,input:StartTranscodeSession)->std::result::Result<StartTranscodeSessionSuccess,StartTranscodeSessionError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::TranscodeTypeParameterCodec::encode_value(&input.transcode_type).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/10" },e))?});
    if let std::option::Option::Some(value)=&input.transcode_session_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::TranscodeSessionIdParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.advanced_subtitles {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::AdvancedSubtitlesParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.platform {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::StartTranscodeSessionQueryPlatformCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/13" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::StartTranscodeSessionPathExtensionCodec::encode_value(&input.extension).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/14" },e))?});
    if let std::option::Option::Some(value)=&input.audio_boost {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::StartTranscodeSessionQueryAudioBoostCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.audio_channel_count {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::StartTranscodeSessionQueryAudioChannelCountCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.auto_adjust_quality {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::StartTranscodeSessionQueryAutoAdjustQualityCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.auto_adjust_subtitle {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::StartTranscodeSessionQueryAutoAdjustSubtitleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.direct_play {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::StartTranscodeSessionQueryDirectPlayCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.direct_stream {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::StartTranscodeSessionQueryDirectStreamCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.direct_stream_audio {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::StartTranscodeSessionQueryDirectStreamAudioCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.disable_resolution_rotation {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::StartTranscodeSessionQueryDisableResolutionRotationCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.has_mde {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::StartTranscodeSessionQueryHasMdeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/23" },e))?});
    }
    if let std::option::Option::Some(value)=&input.location {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[14],value:crate::codecs::StartTranscodeSessionQueryLocationCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/24" },e))?});
    }
    if let std::option::Option::Some(value)=&input.media_buffer_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[15],value:crate::codecs::StartTranscodeSessionQueryMediaBufferSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/25" },e))?});
    }
    if let std::option::Option::Some(value)=&input.media_index {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[16],value:crate::codecs::StartTranscodeSessionQueryMediaIndexCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/26" },e))?});
    }
    if let std::option::Option::Some(value)=&input.music_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[17],value:crate::codecs::StartTranscodeSessionQueryMusicBitrateCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/27" },e))?});
    }
    if let std::option::Option::Some(value)=&input.offset {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[18],value:crate::codecs::StartTranscodeSessionQueryOffsetCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/28" },e))?});
    }
    if let std::option::Option::Some(value)=&input.part_index {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[19],value:crate::codecs::StartTranscodeSessionQueryPartIndexCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/29" },e))?});
    }
    if let std::option::Option::Some(value)=&input.path {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[20],value:crate::codecs::StartTranscodeSessionQueryPathCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/30" },e))?});
    }
    if let std::option::Option::Some(value)=&input.peak_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[21],value:crate::codecs::StartTranscodeSessionQueryPeakBitrateCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/31" },e))?});
    }
    if let std::option::Option::Some(value)=&input.photo_resolution {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[22],value:crate::codecs::StartTranscodeSessionQueryPhotoResolutionCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/32" },e))?});
    }
    if let std::option::Option::Some(value)=&input.protocol {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[23],value:crate::codecs::StartTranscodeSessionQueryProtocolCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/33" },e))?});
    }
    if let std::option::Option::Some(value)=&input.seconds_per_segment {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[24],value:crate::codecs::StartTranscodeSessionQuerySecondsPerSegmentCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/34" },e))?});
    }
    if let std::option::Option::Some(value)=&input.subtitle_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[25],value:crate::codecs::StartTranscodeSessionQuerySubtitleSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/35" },e))?});
    }
    if let std::option::Option::Some(value)=&input.subtitles {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[26],value:crate::codecs::StartTranscodeSessionQuerySubtitlesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/36" },e))?});
    }
    if let std::option::Option::Some(value)=&input.max_video_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[27],value:crate::codecs::StartTranscodeSessionQueryMaxVideoBitrateCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/37" },e))?});
    }
    if let std::option::Option::Some(value)=&input.video_resolution {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[28],value:crate::codecs::StartTranscodeSessionQueryVideoResolutionCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/38" },e))?});
    }
    if let std::option::Option::Some(value)=&input.copyts {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[29],value:crate::codecs::StartTranscodeSessionQueryCopytsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/39" },e))?});
    }
    if let std::option::Option::Some(value)=&input.video_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[30],value:crate::codecs::StartTranscodeSessionQueryVideoBitrateCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/40" },e))?});
    }
    if let std::option::Option::Some(value)=&input.video_quality {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[31],value:crate::codecs::StartTranscodeSessionQueryVideoQualityCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/41" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_client_profile_extra {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[32],value:crate::codecs::StartTranscodeSessionHeaderXPlexClientProfileExtraCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/42" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_client_profile_name {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[33],value:crate::codecs::StartTranscodeSessionHeaderXPlexClientProfileNameCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/43" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_session_identifier {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[34],value:crate::codecs::StartTranscodeSessionHeaderXPlexSessionIdentifierCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/parameters/44" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::StartTranscodeSessionResponse200ApplicationVndAppleMpegurlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/vnd.apple.mpegurl",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(StartTranscodeSessionSuccess::Status200ApplicationVndAppleMpegurl(response))}
        },
        (0,std::option::Option::Some(1),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::StartTranscodeSessionResponse200TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(StartTranscodeSessionSuccess::Status200TextHtml(response))}
        },
        (0,std::option::Option::Some(2),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"video/x-matroska",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(StartTranscodeSessionSuccess::Status200VideoXMatroska(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(StartTranscodeSessionError::Api(std::boxed::Box::new(StartTranscodeSessionApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response403TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/403" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/403" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/403" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/403" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(StartTranscodeSessionError::Api(std::boxed::Box::new(StartTranscodeSessionApiError::Status403(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1{transcodeType}~1:~1transcode~1universal~1start.{extension}/get/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(StartTranscodeSessionError::Api(std::boxed::Box::new(StartTranscodeSessionApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::start_transcode_session as operation;\n\npub async fn first_request(api_key: String, parameter_transcode_type: plex_api::models::TranscodeTypeParameter, parameter_extension: plex_api::models::StartTranscodeSessionPathExtension)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::StartTranscodeSession::new(parameter_transcode_type, parameter_extension);\n    let response=client.start_transcode_session(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
