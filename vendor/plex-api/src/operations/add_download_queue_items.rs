//! Available: 0.2.0  Add items to the download queue
//! OpenAPI operation: addDownloadQueueItems. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct AddDownloadQueueItems {
    /// Indicates how incompatible advanced subtitles (such as ass/ssa) should be included: * 'burn' - Burn incompatible advanced text subtitles into the video stream * 'text' - Transcode incompatible advanced text subtitles to a compatible text format, even if some markup is lost. Sent as the query parameter &#96;advancedSubtitles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/10
    pub advanced_subtitles:std::option::Option<crate::models::AdvancedSubtitlesParameter>,
    /// Percentage of original audio loudness to use when transcoding (100 is equivalent to original volume, 50 is half, 200 is double, etc). Sent as the query parameter &#96;audioBoost&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/11
    pub audio_boost:std::option::Option<crate::models::AudioBoostParameter>,
    /// Target video number of audio channels. Sent as the query parameter &#96;audioChannelCount&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/12
    pub audio_channel_count:std::option::Option<crate::models::AudioChannelCountParameter>,
    /// Indicates the client supports ABR. Sent as the query parameter &#96;autoAdjustQuality&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/13
    pub auto_adjust_quality:std::option::Option<crate::models::AutoAdjustQualityParameter>,
    /// Indicates if the server should adjust subtitles based on Voice Activity Data. Sent as the query parameter &#96;autoAdjustSubtitle&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/14
    pub auto_adjust_subtitle:std::option::Option<crate::models::AutoAdjustSubtitleParameter>,
    /// Indicates the client supports direct playing the indicated content. Sent as the query parameter &#96;directPlay&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/15
    pub direct_play:std::option::Option<crate::models::DirectPlayParameter>,
    /// Indicates the client supports direct streaming the video of the indicated content. Sent as the query parameter &#96;directStream&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/16
    pub direct_stream:std::option::Option<crate::models::DirectStreamParameter>,
    /// Indicates the client supports direct streaming the audio of the indicated content. Sent as the query parameter &#96;directStreamAudio&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/17
    pub direct_stream_audio:std::option::Option<crate::models::DirectStreamAudioParameter>,
    /// Indicates if resolution should be adjusted for orientation. Sent as the query parameter &#96;disableResolutionRotation&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/18
    pub disable_resolution_rotation:std::option::Option<crate::models::DisableResolutionRotationParameter>,
    /// Ignore client profiles when determining if direct play is possible. Only has an effect when directPlay=1 and both mediaIndex and partIndex are specified and neither are -1. Sent as the query parameter &#96;hasMDE&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/19
    pub has_mde:std::option::Option<crate::models::HasMdeParameter>,
    /// Network type of the client, can be used to help determine target bitrate. Sent as the query parameter &#96;location&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/20
    pub location:std::option::Option<crate::models::LocationParameter>,
    /// Buffer size used in playback (in KB). Clients should specify a lower bound if not known exactly. This value could make the difference between transcoding and direct play on bandwidth constrained networks. Sent as the query parameter &#96;mediaBufferSize&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/21
    pub media_buffer_size:std::option::Option<crate::models::MediaBufferSizeParameter>,
    /// Index of the media to transcode. -1 or not specified indicates let the server choose. Sent as the query parameter &#96;mediaIndex&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/22
    pub media_index:std::option::Option<crate::models::MediaIndexParameter>,
    /// Target bitrate for audio only files (in kbps, used to transcode). Sent as the query parameter &#96;musicBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/23
    pub music_bitrate:std::option::Option<crate::models::MusicBitrateParameter>,
    /// Offset from the start of the media (in seconds). Sent as the query parameter &#96;offset&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/24
    pub offset:std::option::Option<crate::models::OffsetParameter>,
    /// Index of the part to transcode. -1 or not specified indicates the server should join parts together in a transcode. Sent as the query parameter &#96;partIndex&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/25
    pub part_index:std::option::Option<crate::models::PartIndexParameter>,
    /// Internal PMS path of the media to transcode. Sent as the query parameter &#96;path&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/26
    pub path:std::option::Option<crate::models::PathParameter>,
    /// Maximum bitrate (in kbps) to use in ABR. Sent as the query parameter &#96;peakBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/27
    pub peak_bitrate:std::option::Option<crate::models::PeakBitrateParameter>,
    /// Target photo resolution. Sent as the query parameter &#96;photoResolution&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/28
    pub photo_resolution:std::option::Option<crate::models::PhotoResolutionParameter>,
    /// Indicates the network streaming protocol to be used for the transcode session: * 'http' - include the file in the http response such as MKV streaming * 'hls' - hls stream (RFC 8216) * 'dash' - dash stream (ISO/IEC 23009-1:2022). Sent as the query parameter &#96;protocol&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/29
    pub protocol:std::option::Option<crate::models::ProtocolParameter>,
    /// Number of seconds to include in each transcoded segment. Sent as the query parameter &#96;secondsPerSegment&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/30
    pub seconds_per_segment:std::option::Option<crate::models::SecondsPerSegmentParameter>,
    /// Percentage of original subtitle size to use when burning subtitles (100 is equivalent to original size, 50 is half, ect). Sent as the query parameter &#96;subtitleSize&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/31
    pub subtitle_size:std::option::Option<crate::models::SubtitleSizeParameter>,
    /// Indicates how subtitles should be included: * 'auto' - Compute the appropriate subtitle setting automatically * 'burn' - Burn the selected subtitle; auto if no selected subtitle * 'none' - Ignore all subtitle streams * 'sidecar' - The selected subtitle should be provided as a sidecar * 'embedded' - The selected subtitle should be provided as an embedded stream * 'segmented' - The selected subtitle should be provided as a segmented stream. Sent as the query parameter &#96;subtitles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/32
    pub subtitles:std::option::Option<crate::models::SubtitlesParameter>,
    /// Target video bitrate (in kbps). Sent as the query parameter &#96;videoBitrate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/33
    pub video_bitrate:std::option::Option<crate::models::VideoBitrateParameter>,
    /// Target photo quality. Sent as the query parameter &#96;videoQuality&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/34
    pub video_quality:std::option::Option<crate::models::VideoQualityParameter>,
    /// Target maximum video resolution. Sent as the query parameter &#96;videoResolution&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/35
    pub video_resolution:std::option::Option<crate::models::VideoResolutionParameter>,
    /// The queue id. Sent in the path as &#96;queueId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/36
    pub queue_id:crate::models::AddDownloadQueueItemsPathQueueId,
    /// Keys to add. Sent as the query parameter &#96;keys&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/parameters/37
    pub keys:crate::models::AddDownloadQueueItemsQueryKeys,
}
impl AddDownloadQueueItems {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(queue_id:crate::models::AddDownloadQueueItemsPathQueueId,keys:crate::models::AddDownloadQueueItemsQueryKeys)->Self { Self{advanced_subtitles:std::option::Option::None,audio_boost:std::option::Option::None,audio_channel_count:std::option::Option::None,auto_adjust_quality:std::option::Option::None,auto_adjust_subtitle:std::option::Option::None,direct_play:std::option::Option::None,direct_stream:std::option::Option::None,direct_stream_audio:std::option::Option::None,disable_resolution_rotation:std::option::Option::None,has_mde:std::option::Option::None,location:std::option::Option::None,media_buffer_size:std::option::Option::None,media_index:std::option::Option::None,music_bitrate:std::option::Option::None,offset:std::option::Option::None,part_index:std::option::Option::None,path:std::option::Option::None,peak_bitrate:std::option::Option::None,photo_resolution:std::option::Option::None,protocol:std::option::Option::None,seconds_per_segment:std::option::Option::None,subtitle_size:std::option::Option::None,subtitles:std::option::Option::None,video_bitrate:std::option::Option::None,video_quality:std::option::Option::None,video_resolution:std::option::Option::None,queue_id:queue_id,keys:keys,} }
    #[must_use]
    pub fn with_advanced_subtitles(mut self,value:crate::models::AdvancedSubtitlesParameter)->Self{self.advanced_subtitles=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_audio_boost(mut self,value:crate::models::AudioBoostParameter)->Self{self.audio_boost=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_audio_channel_count(mut self,value:crate::models::AudioChannelCountParameter)->Self{self.audio_channel_count=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_auto_adjust_quality(mut self,value:crate::models::AutoAdjustQualityParameter)->Self{self.auto_adjust_quality=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_auto_adjust_subtitle(mut self,value:crate::models::AutoAdjustSubtitleParameter)->Self{self.auto_adjust_subtitle=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_direct_play(mut self,value:crate::models::DirectPlayParameter)->Self{self.direct_play=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_direct_stream(mut self,value:crate::models::DirectStreamParameter)->Self{self.direct_stream=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_direct_stream_audio(mut self,value:crate::models::DirectStreamAudioParameter)->Self{self.direct_stream_audio=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_disable_resolution_rotation(mut self,value:crate::models::DisableResolutionRotationParameter)->Self{self.disable_resolution_rotation=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_has_mde(mut self,value:crate::models::HasMdeParameter)->Self{self.has_mde=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_location(mut self,value:crate::models::LocationParameter)->Self{self.location=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_media_buffer_size(mut self,value:crate::models::MediaBufferSizeParameter)->Self{self.media_buffer_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_media_index(mut self,value:crate::models::MediaIndexParameter)->Self{self.media_index=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_music_bitrate(mut self,value:crate::models::MusicBitrateParameter)->Self{self.music_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_offset(mut self,value:crate::models::OffsetParameter)->Self{self.offset=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_part_index(mut self,value:crate::models::PartIndexParameter)->Self{self.part_index=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_path(mut self,value:crate::models::PathParameter)->Self{self.path=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_peak_bitrate(mut self,value:crate::models::PeakBitrateParameter)->Self{self.peak_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_photo_resolution(mut self,value:crate::models::PhotoResolutionParameter)->Self{self.photo_resolution=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_protocol(mut self,value:crate::models::ProtocolParameter)->Self{self.protocol=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_seconds_per_segment(mut self,value:crate::models::SecondsPerSegmentParameter)->Self{self.seconds_per_segment=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_subtitle_size(mut self,value:crate::models::SubtitleSizeParameter)->Self{self.subtitle_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_subtitles(mut self,value:crate::models::SubtitlesParameter)->Self{self.subtitles=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_video_bitrate(mut self,value:crate::models::VideoBitrateParameter)->Self{self.video_bitrate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_video_quality(mut self,value:crate::models::VideoQualityParameter)->Self{self.video_quality=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_video_resolution(mut self,value:crate::models::VideoResolutionParameter)->Self{self.video_resolution=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AddDownloadQueueItemsSuccess {
    /// HTTP 200 application/json. [`crate::models::AddDownloadQueueItemsResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/responses/200
    Status200(crate::http::ApiResponse<crate::models::AddDownloadQueueItemsResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AddDownloadQueueItemsApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1add/post/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl AddDownloadQueueItemsSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::AddDownloadQueueItemsResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::AddDownloadQueueItemsResponse200{self.into_response().data}
}
impl std::ops::Deref for AddDownloadQueueItemsSuccess{type Target=crate::http::ApiResponse<crate::models::AddDownloadQueueItemsResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for AddDownloadQueueItemsApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","POST /downloadQueue/{queueId}/add",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","POST /downloadQueue/{queueId}/add",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","POST /downloadQueue/{queueId}/add",response.status),}}}
impl AddDownloadQueueItemsApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for AddDownloadQueueItemsApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum AddDownloadQueueItemsError{Api(std::boxed::Box<AddDownloadQueueItemsApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for AddDownloadQueueItemsError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl AddDownloadQueueItemsError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for AddDownloadQueueItemsError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for AddDownloadQueueItemsError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"addDownloadQueueItems",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post" } },method:"POST",path_template:"/downloadQueue/{queueId}/add",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"advancedSubtitles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"audioBoost",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"audioChannelCount",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"autoAdjustQuality",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"autoAdjustSubtitle",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"directPlay",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"directStream",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"directStreamAudio",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"disableResolutionRotation",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"hasMDE",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"location",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"mediaBufferSize",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"mediaIndex",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"musicBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"offset",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/24" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Number),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"partIndex",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/25" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"path",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/26" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"peakBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/27" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"photoResolution",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/28" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"protocol",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/29" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"secondsPerSegment",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/30" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"subtitleSize",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/31" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"subtitles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/32" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"videoBitrate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/33" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"videoQuality",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/34" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"videoResolution",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/35" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"queueId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/36" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"keys",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/37" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:false,shape:crate::http::Shape::Array(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute addDownloadQueueItems once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::add_download_queue_items as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::AddDownloadQueueItems)->std::result::Result<operation::AddDownloadQueueItemsSuccess,operation::AddDownloadQueueItemsError> {
///     client.add_download_queue_items(input).await
/// }
/// ```
pub async fn add_download_queue_items<T:crate::http::Transport>(client:&crate::http::Client<T>,input:AddDownloadQueueItems)->std::result::Result<AddDownloadQueueItemsSuccess,AddDownloadQueueItemsError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.advanced_subtitles {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::AdvancedSubtitlesParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.audio_boost {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::AudioBoostParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.audio_channel_count {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::AudioChannelCountParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.auto_adjust_quality {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::AutoAdjustQualityParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.auto_adjust_subtitle {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::AutoAdjustSubtitleParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.direct_play {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::DirectPlayParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.direct_stream {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::DirectStreamParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.direct_stream_audio {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::DirectStreamAudioParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.disable_resolution_rotation {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::DisableResolutionRotationParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.has_mde {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::HasMdeParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.location {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::LocationParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.media_buffer_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::MediaBufferSizeParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.media_index {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::MediaIndexParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.music_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::MusicBitrateParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/23" },e))?});
    }
    if let std::option::Option::Some(value)=&input.offset {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[14],value:crate::codecs::OffsetParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/24" },e))?});
    }
    if let std::option::Option::Some(value)=&input.part_index {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[15],value:crate::codecs::PartIndexParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/25" },e))?});
    }
    if let std::option::Option::Some(value)=&input.path {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[16],value:crate::codecs::PathParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/26" },e))?});
    }
    if let std::option::Option::Some(value)=&input.peak_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[17],value:crate::codecs::PeakBitrateParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/27" },e))?});
    }
    if let std::option::Option::Some(value)=&input.photo_resolution {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[18],value:crate::codecs::PhotoResolutionParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/28" },e))?});
    }
    if let std::option::Option::Some(value)=&input.protocol {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[19],value:crate::codecs::ProtocolParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/29" },e))?});
    }
    if let std::option::Option::Some(value)=&input.seconds_per_segment {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[20],value:crate::codecs::SecondsPerSegmentParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/30" },e))?});
    }
    if let std::option::Option::Some(value)=&input.subtitle_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[21],value:crate::codecs::SubtitleSizeParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/31" },e))?});
    }
    if let std::option::Option::Some(value)=&input.subtitles {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[22],value:crate::codecs::SubtitlesParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/32" },e))?});
    }
    if let std::option::Option::Some(value)=&input.video_bitrate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[23],value:crate::codecs::VideoBitrateParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/33" },e))?});
    }
    if let std::option::Option::Some(value)=&input.video_quality {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[24],value:crate::codecs::VideoQualityParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/34" },e))?});
    }
    if let std::option::Option::Some(value)=&input.video_resolution {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[25],value:crate::codecs::VideoResolutionParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/35" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[26],value:crate::codecs::AddDownloadQueueItemsPathQueueIdCodec::encode_value(&input.queue_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/36" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[27],value:crate::codecs::AddDownloadQueueItemsQueryKeysCodec::encode_value(&input.keys).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/parameters/37" },e))?});
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::AddDownloadQueueItemsResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(AddDownloadQueueItemsSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(AddDownloadQueueItemsError::Api(std::boxed::Box::new(AddDownloadQueueItemsApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(AddDownloadQueueItemsError::Api(std::boxed::Box::new(AddDownloadQueueItemsApiError::Status401(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1add/post/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(AddDownloadQueueItemsError::Api(std::boxed::Box::new(AddDownloadQueueItemsApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::add_download_queue_items as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::AddDownloadQueueItems::new(\"0\".parse::<plex_api::JsonInteger>()?, vec![\"/library/metadata/3\".into(),\"/library/metadata/6\".into()]);\n    let response=client.add_download_queue_items(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
