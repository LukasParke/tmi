//! Makes a new play queue for a device. The source of the playqueue can either be a URI, or a playlist. The response is a media container with the initial items in the queue. Each item in the queue will be a regular item but with &#96;playQueueItemID&#96; - a unique ID since the queue could have repeated items with the same &#96;ratingKey&#96;. Note: Either &#96;uri&#96; or &#96;playlistID&#96; must be specified
//! OpenAPI operation: createPlayQueue. Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct CreatePlayQueue {
    /// The content URI for what we're playing. Sent as the query parameter &#96;uri&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/10
    pub uri:std::option::Option<crate::models::CreatePlayQueueQueryUri>,
    /// the ID of the playlist we're playing. Sent as the query parameter &#96;playlistID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/11
    pub playlist_id:std::option::Option<crate::models::CreatePlayQueueQueryPlaylistId>,
    /// The type of play queue to create. Sent as the query parameter &#96;type&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/12
    pub type_:crate::models::CreatePlayQueueQueryType,
    /// The key of the first item to play, defaults to the first in the play queue. Sent as the query parameter &#96;key&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/13
    pub key:std::option::Option<crate::models::CreatePlayQueueQueryKey>,
    /// Whether to shuffle the playlist, defaults to 0. Sent as the query parameter &#96;shuffle&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/14
    pub shuffle:std::option::Option<crate::models::CreatePlayQueueQueryShuffle>,
    /// If the PQ is bigger than the window, fill any empty space with wraparound items, defaults to 0. Sent as the query parameter &#96;repeat&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/15
    pub repeat:std::option::Option<crate::models::CreatePlayQueueQueryRepeat>,
    /// Whether to create a continuous play queue (e.g. from an episode), defaults to 0. Sent as the query parameter &#96;continuous&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/16
    pub continuous:std::option::Option<crate::models::CreatePlayQueueQueryContinuous>,
    /// Number of trailers to prepend a movie with not including the pre-roll. If omitted the pre-roll will not be returned in the play queue. When resuming a movie &#96;extrasPrefixCount&#96; should be omitted as a parameter instead of passing 0. Sent as the query parameter &#96;extrasPrefixCount&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/17
    pub extras_prefix_count:std::option::Option<crate::models::CreatePlayQueueQueryExtrasPrefixCount>,
    /// Only applies to queues of type photo, whether to retrieve all descendent photos from an album or section, defaults to 1. Sent as the query parameter &#96;recursive&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/18
    pub recursive:std::option::Option<crate::models::CreatePlayQueueQueryRecursive>,
    /// Only applies to queues of type show or seasons, whether to return a queue that is started on the On Deck episode if one exists. Otherwise begins the play queue on the beginning of the show or season. Sent as the query parameter &#96;onDeck&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/parameters/19
    pub on_deck:std::option::Option<crate::models::CreatePlayQueueQueryOnDeck>,
}
impl CreatePlayQueue {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(type_:crate::models::CreatePlayQueueQueryType)->Self { Self{uri:std::option::Option::None,playlist_id:std::option::Option::None,type_:type_,key:std::option::Option::None,shuffle:std::option::Option::None,repeat:std::option::Option::None,continuous:std::option::Option::None,extras_prefix_count:std::option::Option::None,recursive:std::option::Option::None,on_deck:std::option::Option::None,} }
    #[must_use]
    pub fn with_uri(mut self,value:crate::models::CreatePlayQueueQueryUri)->Self{self.uri=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_playlist_id(mut self,value:crate::models::CreatePlayQueueQueryPlaylistId)->Self{self.playlist_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_key(mut self,value:crate::models::CreatePlayQueueQueryKey)->Self{self.key=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_shuffle(mut self,value:crate::models::CreatePlayQueueQueryShuffle)->Self{self.shuffle=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_repeat(mut self,value:crate::models::CreatePlayQueueQueryRepeat)->Self{self.repeat=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_continuous(mut self,value:crate::models::CreatePlayQueueQueryContinuous)->Self{self.continuous=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_extras_prefix_count(mut self,value:crate::models::CreatePlayQueueQueryExtrasPrefixCount)->Self{self.extras_prefix_count=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_recursive(mut self,value:crate::models::CreatePlayQueueQueryRecursive)->Self{self.recursive=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_on_deck(mut self,value:crate::models::CreatePlayQueueQueryOnDeck)->Self{self.on_deck=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum CreatePlayQueueSuccess {
    /// HTTP 200 application/json. [`crate::models::CreatePlayQueueResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/responses/200
    Status200(crate::http::ApiResponse<crate::models::CreatePlayQueueResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum CreatePlayQueueApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1playQueues/post/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
}
impl CreatePlayQueueSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::CreatePlayQueueResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::CreatePlayQueueResponse200{self.into_response().data}
}
impl std::ops::Deref for CreatePlayQueueSuccess{type Target=crate::http::ApiResponse<crate::models::CreatePlayQueueResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for CreatePlayQueueApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","POST /playQueues",response.status),}}}
impl CreatePlayQueueApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,}}
}
impl std::error::Error for CreatePlayQueueApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum CreatePlayQueueError{Api(std::boxed::Box<CreatePlayQueueApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for CreatePlayQueueError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl CreatePlayQueueError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for CreatePlayQueueError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for CreatePlayQueueError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"createPlayQueue",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post" } },method:"POST",path_template:"/playQueues",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"uri",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"playlistID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"type",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/12" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"key",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"shuffle",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"repeat",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"continuous",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"extrasPrefixCount",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"recursive",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"onDeck",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute createPlayQueue once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::create_play_queue as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::CreatePlayQueue)->std::result::Result<operation::CreatePlayQueueSuccess,operation::CreatePlayQueueError> {
///     client.create_play_queue(input).await
/// }
/// ```
pub async fn create_play_queue<T:crate::http::Transport>(client:&crate::http::Client<T>,input:CreatePlayQueue)->std::result::Result<CreatePlayQueueSuccess,CreatePlayQueueError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.uri {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::CreatePlayQueueQueryUriCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.playlist_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::CreatePlayQueueQueryPlaylistIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/11" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::CreatePlayQueueQueryTypeCodec::encode_value(&input.type_).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/12" },e))?});
    if let std::option::Option::Some(value)=&input.key {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::CreatePlayQueueQueryKeyCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.shuffle {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::CreatePlayQueueQueryShuffleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.repeat {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::CreatePlayQueueQueryRepeatCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.continuous {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::CreatePlayQueueQueryContinuousCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.extras_prefix_count {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::CreatePlayQueueQueryExtrasPrefixCountCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.recursive {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::CreatePlayQueueQueryRecursiveCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.on_deck {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::CreatePlayQueueQueryOnDeckCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/parameters/19" },e))?});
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
            let data=crate::codecs::CreatePlayQueueResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(CreatePlayQueueSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playQueues/post/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(CreatePlayQueueError::Api(std::boxed::Box::new(CreatePlayQueueApiError::Status400(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::create_play_queue as operation;\n\npub async fn first_request(api_key: String, parameter_type_: plex_api::models::CreatePlayQueueQueryType)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::CreatePlayQueue::new(parameter_type_);\n    let response=client.create_play_queue(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
