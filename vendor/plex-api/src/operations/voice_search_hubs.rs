//! Perform a search tailored to voice input and get the result as hubs  This endpoint performs a search specifically tailored towards voice or other imprecise input which may work badly with the substring and spell-checking heuristics used by the &#96;/hubs/search&#96; endpoint. It uses a &#91;Levenshtein distance&#93;(<https://en.wikipedia.org/wiki/Levenshtein_distance>) heuristic to search titles, and as such is much slower than the other search endpoint. Whenever possible, clients should limit the search to the appropriate type.  Results, as well as their containing per-type hubs, contain a &#96;distance&#96; attribute which can be used to judge result quality.
//! OpenAPI operation: voiceSearchHubs. Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct VoiceSearchHubs {
    /// The type of media to retrieve or filter by. 1 = movie 2 = show 3 = season 4 = episode 5 = trailer 7 = person 8 = artist 9 = album 10 = track 12 = clip 13 = photo 14 = photoalbum 15 = playlist 16 = playlistfolder 18 = collection E.g. A movie library will not return anything with type 3 as there are no seasons for movie libraries. Sent as the query parameter &#96;type&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/parameters/10
    pub type_:std::option::Option<crate::models::TypeParameter>,
    /// The query term. Sent as the query parameter &#96;query&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/parameters/11
    pub query:crate::models::VoiceSearchHubsQueryQuery,
    /// The number of items to return per hub. 3 if not specified. Sent as the query parameter &#96;limit&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/parameters/12
    pub limit:std::option::Option<crate::models::VoiceSearchHubsQueryLimit>,
    /// Include collection results in search hubs. Sent as the query parameter &#96;includeCollections&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/parameters/13
    pub include_collections:std::option::Option<crate::models::VoiceSearchHubsQueryIncludeCollections>,
}
impl VoiceSearchHubs {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(query:crate::models::VoiceSearchHubsQueryQuery)->Self { Self{type_:std::option::Option::None,query:query,limit:std::option::Option::None,include_collections:std::option::Option::None,} }
    #[must_use]
    pub fn with_type_(mut self,value:crate::models::TypeParameter)->Self{self.type_=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_limit(mut self,value:crate::models::VoiceSearchHubsQueryLimit)->Self{self.limit=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_collections(mut self,value:crate::models::VoiceSearchHubsQueryIncludeCollections)->Self{self.include_collections=std::option::Option::Some(value);self}
}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct VoiceSearchHubsStatus200Headers {
    /// Wire header X-Plex-Container-Start. Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Start
    pub x_plex_container_start:std::option::Option<crate::models::XPlexContainerStartHeader>,
    /// Wire header X-Plex-Container-Total-Size. Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Total-Size
    pub x_plex_container_total_size:std::option::Option<crate::models::XPlexContainerTotalSizeHeader>,
}
impl VoiceSearchHubsStatus200Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_total_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::XPlexContainerStartHeader)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_total_size(mut self,value:crate::models::XPlexContainerTotalSizeHeader)->Self{self.x_plex_container_total_size=std::option::Option::Some(value);self}
}
impl std::default::Default for VoiceSearchHubsStatus200Headers{fn default()->Self{Self::new()}}
impl VoiceSearchHubsStatus200Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.x_plex_container_start {
        let value=crate::codecs::XPlexContainerStartHeaderCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Start".into(),text.into_bytes()));
        }
        if let std::option::Option::Some(value)=&self.x_plex_container_total_size {
        let value=crate::codecs::XPlexContainerTotalSizeHeaderCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Total-Size".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let x_plex_container_start=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::XPlexContainerStartHeaderCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let x_plex_container_total_size=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::XPlexContainerTotalSizeHeaderCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        std::result::Result::Ok(Self{x_plex_container_start,x_plex_container_total_size})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum VoiceSearchHubsSuccess {
    /// HTTP 200 application/json. [`crate::models::VoiceSearchHubsResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::VoiceSearchHubsResponse200,VoiceSearchHubsStatus200Headers>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum VoiceSearchHubsApiError {
    /// HTTP 400 text/html. [`crate::models::VoiceSearchHubsResponse400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1hubs~1search~1voice/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::VoiceSearchHubsResponse400TextHtml,()>),
}
impl VoiceSearchHubsSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::VoiceSearchHubsResponse200,VoiceSearchHubsStatus200Headers>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::VoiceSearchHubsResponse200{self.into_response().data}
}
impl std::ops::Deref for VoiceSearchHubsSuccess{type Target=crate::http::ApiResponse<crate::models::VoiceSearchHubsResponse200,VoiceSearchHubsStatus200Headers>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for VoiceSearchHubsApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /hubs/search/voice",response.status),}}}
impl VoiceSearchHubsApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,}}
}
impl std::error::Error for VoiceSearchHubsApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum VoiceSearchHubsError{Api(std::boxed::Box<VoiceSearchHubsApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for VoiceSearchHubsError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl VoiceSearchHubsError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for VoiceSearchHubsError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for VoiceSearchHubsError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"voiceSearchHubs",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get" } },method:"GET",path_template:"/hubs/search/voice",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"type",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"query",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"limit",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeCollections",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute voiceSearchHubs once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::voice_search_hubs as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::VoiceSearchHubs)->std::result::Result<operation::VoiceSearchHubsSuccess,operation::VoiceSearchHubsError> {
///     client.voice_search_hubs(input).await
/// }
/// ```
pub async fn voice_search_hubs<T:crate::http::Transport>(client:&crate::http::Client<T>,input:VoiceSearchHubs)->std::result::Result<VoiceSearchHubsSuccess,VoiceSearchHubsError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.type_ {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::TypeParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/10" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::VoiceSearchHubsQueryQueryCodec::encode_value(&input.query).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/11" },e))?});
    if let std::option::Option::Some(value)=&input.limit {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::VoiceSearchHubsQueryLimitCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_collections {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::VoiceSearchHubsQueryIncludeCollectionsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/parameters/13" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=VoiceSearchHubsStatus200Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200" },e))?;
            let data=crate::codecs::VoiceSearchHubsResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(VoiceSearchHubsSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::VoiceSearchHubsResponse400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1hubs~1search~1voice/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(VoiceSearchHubsError::Api(std::boxed::Box::new(VoiceSearchHubsApiError::Status400(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::voice_search_hubs as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::VoiceSearchHubs::new(\"x\".into());\n    let response=client.voice_search_hubs(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
