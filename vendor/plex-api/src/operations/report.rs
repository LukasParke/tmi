//! This endpoint is hit during media playback for an item. It must be hit whenever the play state changes, or in the absence of a play state change, in a regular fashion (generally this means every 10 seconds on a LAN/WAN, and every 20 seconds over cellular).
//! OpenAPI operation: report. Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct Report {
    /// The details key for the item. Sent as the query parameter &#96;key&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/10
    pub key:std::option::Option<crate::models::ReportQueryKey>,
    /// The rating key attribute for the item. Sent as the query parameter &#96;ratingKey&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/11
    pub rating_key:std::option::Option<crate::models::ReportQueryRatingKey>,
    /// The current state of the media. Sent as the query parameter &#96;state&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/12
    pub state:std::option::Option<crate::models::ReportQueryState>,
    /// If playing media from a play queue, the play queue's ID. Sent as the query parameter &#96;playQueueItemID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/13
    pub play_queue_item_id:std::option::Option<crate::models::ReportQueryPlayQueueItemId>,
    /// The current time offset of playback in ms. Sent as the query parameter &#96;time&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/14
    pub time:std::option::Option<crate::models::ReportQueryTime>,
    /// The total duration of the item in ms. Sent as the query parameter &#96;duration&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/15
    pub duration:std::option::Option<crate::models::ReportQueryDuration>,
    /// When state is &#96;stopped&#96;, a flag indicating whether or not the client is going to continue playing anothe item. Sent as the query parameter &#96;continuing&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/16
    pub continuing:std::option::Option<crate::models::ReportQueryContinuing>,
    /// Used when a sync client comes online and is syncing media timelines, holds the time at which the playback state was last updated. Sent as the query parameter &#96;updated&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/17
    pub updated:std::option::Option<crate::models::ReportQueryUpdated>,
    /// Also used by sync clients, used to indicate that a timeline is being synced from being offline, as opposed to being "live". Sent as the query parameter &#96;offline&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/18
    pub offline:std::option::Option<crate::models::ReportQueryOffline>,
    /// Time in seconds till first frame is displayed. Sent only on the first playing timeline request. Sent as the query parameter &#96;timeToFirstFrame&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/19
    pub time_to_first_frame:std::option::Option<crate::models::ReportQueryTimeToFirstFrame>,
    /// Time in seconds spent buffering since last request. Sent as the query parameter &#96;timeStalled&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/20
    pub time_stalled:std::option::Option<crate::models::ReportQueryTimeStalled>,
    /// Bandwidth in kbps as estimated by the client. Sent as the query parameter &#96;bandwidth&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/21
    pub bandwidth:std::option::Option<crate::models::ReportQueryBandwidth>,
    /// Amount of time in seconds buffered by client. Omit if computed by &#96;bufferedSize&#96; below. Sent as the query parameter &#96;bufferedTime&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/22
    pub buffered_time:std::option::Option<crate::models::ReportQueryBufferedTime>,
    /// Size in kilobytes of data buffered by client. Omit if computed by &#96;bufferedTime&#96; above. Sent as the query parameter &#96;bufferedSize&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/23
    pub buffered_size:std::option::Option<crate::models::ReportQueryBufferedSize>,
    /// Groups timeline reports (e.g. /playQueues/123). Sent as the query parameter &#96;containerKey&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/24
    pub container_key:std::option::Option<crate::models::ReportQueryContainerKey>,
    /// Global unique identifier for the item. Sent as the query parameter &#96;guid&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/25
    pub guid:std::option::Option<crate::models::ReportQueryGuid>,
    /// Identifies the play queue itself (distinct from playQueueItemID). Sent as the query parameter &#96;playQueueID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/26
    pub play_queue_id:std::option::Option<crate::models::ReportQueryPlayQueueId>,
    /// Alternative to key/ratingKey (legacy). Sent as the query parameter &#96;url&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/27
    pub url:std::option::Option<crate::models::ReportQueryUrl>,
    /// Unique per client playback session. Used if a client can playback multiple items at a time (such as a browser with multiple tabs). Sent as the header &#96;X-Plex-Session-Identifier&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/parameters/28
    pub x_plex_session_identifier:std::option::Option<crate::models::ReportHeaderXPlexSessionIdentifier>,
}
impl Report {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{key:std::option::Option::None,rating_key:std::option::Option::None,state:std::option::Option::None,play_queue_item_id:std::option::Option::None,time:std::option::Option::None,duration:std::option::Option::None,continuing:std::option::Option::None,updated:std::option::Option::None,offline:std::option::Option::None,time_to_first_frame:std::option::Option::None,time_stalled:std::option::Option::None,bandwidth:std::option::Option::None,buffered_time:std::option::Option::None,buffered_size:std::option::Option::None,container_key:std::option::Option::None,guid:std::option::Option::None,play_queue_id:std::option::Option::None,url:std::option::Option::None,x_plex_session_identifier:std::option::Option::None,} }
    #[must_use]
    pub fn with_key(mut self,value:crate::models::ReportQueryKey)->Self{self.key=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_rating_key(mut self,value:crate::models::ReportQueryRatingKey)->Self{self.rating_key=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_state(mut self,value:crate::models::ReportQueryState)->Self{self.state=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_play_queue_item_id(mut self,value:crate::models::ReportQueryPlayQueueItemId)->Self{self.play_queue_item_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_time(mut self,value:crate::models::ReportQueryTime)->Self{self.time=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_duration(mut self,value:crate::models::ReportQueryDuration)->Self{self.duration=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_continuing(mut self,value:crate::models::ReportQueryContinuing)->Self{self.continuing=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_updated(mut self,value:crate::models::ReportQueryUpdated)->Self{self.updated=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_offline(mut self,value:crate::models::ReportQueryOffline)->Self{self.offline=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_time_to_first_frame(mut self,value:crate::models::ReportQueryTimeToFirstFrame)->Self{self.time_to_first_frame=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_time_stalled(mut self,value:crate::models::ReportQueryTimeStalled)->Self{self.time_stalled=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_bandwidth(mut self,value:crate::models::ReportQueryBandwidth)->Self{self.bandwidth=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_buffered_time(mut self,value:crate::models::ReportQueryBufferedTime)->Self{self.buffered_time=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_buffered_size(mut self,value:crate::models::ReportQueryBufferedSize)->Self{self.buffered_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_container_key(mut self,value:crate::models::ReportQueryContainerKey)->Self{self.container_key=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_guid(mut self,value:crate::models::ReportQueryGuid)->Self{self.guid=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_play_queue_id(mut self,value:crate::models::ReportQueryPlayQueueId)->Self{self.play_queue_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_url(mut self,value:crate::models::ReportQueryUrl)->Self{self.url=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_session_identifier(mut self,value:crate::models::ReportHeaderXPlexSessionIdentifier)->Self{self.x_plex_session_identifier=std::option::Option::Some(value);self}
}
impl std::default::Default for Report{fn default()->Self{Self::new()}}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ReportSuccess {
    /// HTTP 200 application/json. [`crate::models::ReportResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/responses/200
    Status200(crate::http::ApiResponse<crate::models::ReportResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ReportApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1:~1timeline/post/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
}
impl ReportSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::ReportResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::ReportResponse200{self.into_response().data}
}
impl std::ops::Deref for ReportSuccess{type Target=crate::http::ApiResponse<crate::models::ReportResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for ReportApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","POST /:/timeline",response.status),}}}
impl ReportApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,}}
}
impl std::error::Error for ReportApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum ReportError{Api(std::boxed::Box<ReportApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for ReportError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl ReportError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for ReportError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for ReportError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"report",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post" } },method:"POST",path_template:"/:/timeline",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"key",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"ratingKey",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"state",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"playQueueItemID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"time",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"duration",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"continuing",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"updated",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"offline",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"timeToFirstFrame",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"timeStalled",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"bandwidth",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"bufferedTime",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"bufferedSize",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"containerKey",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/24" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"guid",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/25" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"playQueueID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/26" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"url",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/27" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"X-Plex-Session-Identifier",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/28" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::None}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute report once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::report as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::Report)->std::result::Result<operation::ReportSuccess,operation::ReportError> {
///     client.report(input).await
/// }
/// ```
pub async fn report<T:crate::http::Transport>(client:&crate::http::Client<T>,input:Report)->std::result::Result<ReportSuccess,ReportError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.key {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::ReportQueryKeyCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.rating_key {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::ReportQueryRatingKeyCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.state {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::ReportQueryStateCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.play_queue_item_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::ReportQueryPlayQueueItemIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.time {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::ReportQueryTimeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.duration {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::ReportQueryDurationCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.continuing {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::ReportQueryContinuingCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.updated {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::ReportQueryUpdatedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.offline {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::ReportQueryOfflineCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.time_to_first_frame {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::ReportQueryTimeToFirstFrameCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.time_stalled {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::ReportQueryTimeStalledCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.bandwidth {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::ReportQueryBandwidthCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.buffered_time {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::ReportQueryBufferedTimeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.buffered_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::ReportQueryBufferedSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/23" },e))?});
    }
    if let std::option::Option::Some(value)=&input.container_key {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[14],value:crate::codecs::ReportQueryContainerKeyCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/24" },e))?});
    }
    if let std::option::Option::Some(value)=&input.guid {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[15],value:crate::codecs::ReportQueryGuidCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/25" },e))?});
    }
    if let std::option::Option::Some(value)=&input.play_queue_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[16],value:crate::codecs::ReportQueryPlayQueueIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/26" },e))?});
    }
    if let std::option::Option::Some(value)=&input.url {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[17],value:crate::codecs::ReportQueryUrlCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/27" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_session_identifier {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[18],value:crate::codecs::ReportHeaderXPlexSessionIdentifierCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/parameters/28" },e))?});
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
            let data=crate::codecs::ReportResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(ReportSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1timeline/post/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(ReportError::Api(std::boxed::Box::new(ReportApiError::Status400(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn report_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<ReportSuccess,ReportError>{report(client,Report::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.report_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
