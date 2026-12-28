//! Available: 0.2.0  Grab the media for a download queue item
//! OpenAPI operation: getDownloadQueueMedia. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetDownloadQueueMedia {
    /// The queue id. Sent in the path as &#96;queueId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/parameters/10
    pub queue_id:crate::models::GetDownloadQueueMediaPathQueueId,
    /// The item ids. Sent in the path as &#96;itemId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/parameters/11
    pub item_id:crate::models::GetDownloadQueueMediaPathItemId,
}
impl GetDownloadQueueMedia {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(queue_id:crate::models::GetDownloadQueueMediaPathQueueId,item_id:crate::models::GetDownloadQueueMediaPathItemId)->Self { Self{queue_id:queue_id,item_id:item_id,} }
}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct GetDownloadQueueMediaStatus503Headers {
    /// Wire header Retry-After. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503/headers/Retry-After
    pub retry_after:std::option::Option<crate::models::GetDownloadQueueMediaResponse503HeaderRetryAfter>,
}
impl GetDownloadQueueMediaStatus503Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{retry_after:std::option::Option::None,} }
    #[must_use]
    pub fn with_retry_after(mut self,value:crate::models::GetDownloadQueueMediaResponse503HeaderRetryAfter)->Self{self.retry_after=std::option::Option::Some(value);self}
}
impl std::default::Default for GetDownloadQueueMediaStatus503Headers{fn default()->Self{Self::new()}}
impl GetDownloadQueueMediaStatus503Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.retry_after {
        let value=crate::codecs::GetDownloadQueueMediaResponse503HeaderRetryAfterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503/headers/Retry-After" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"Retry-After",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503/headers/Retry-After" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("Retry-After".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let retry_after=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"Retry-After",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503/headers/Retry-After" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetDownloadQueueMediaResponse503HeaderRetryAfterCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503/headers/Retry-After" },e))?;
        std::result::Result::Ok(Self{retry_after})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetDownloadQueueMediaSuccess {
    /// HTTP 200 application/octet-stream. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/200
    Status200(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetDownloadQueueMediaApiError {
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
    /// HTTP 503 text/html. [`crate::models::GetDownloadQueueMediaResponse503TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503
    Status503(crate::http::ApiResponse<crate::models::GetDownloadQueueMediaResponse503TextHtml,GetDownloadQueueMediaStatus503Headers>),
}
impl GetDownloadQueueMediaSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<std::vec::Vec<u8>,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->std::vec::Vec<u8>{self.into_response().data}
}
impl std::ops::Deref for GetDownloadQueueMediaSuccess{type Target=crate::http::ApiResponse<std::vec::Vec<u8>,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetDownloadQueueMediaApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /downloadQueue/{queueId}/item/{itemId}/media",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","GET /downloadQueue/{queueId}/item/{itemId}/media",response.status),Self::Status503(response)=>write!(f,"{}: the server answered with HTTP {}","GET /downloadQueue/{queueId}/item/{itemId}/media",response.status),}}}
impl GetDownloadQueueMediaApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status401(response)=>response.status,Self::Status404(response)=>response.status,Self::Status503(response)=>response.status,}}
}
impl std::error::Error for GetDownloadQueueMediaApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetDownloadQueueMediaError{Api(std::boxed::Box<GetDownloadQueueMediaApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetDownloadQueueMediaError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetDownloadQueueMediaError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetDownloadQueueMediaError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetDownloadQueueMediaError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getDownloadQueueMedia",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get" } },method:"GET",path_template:"/downloadQueue/{queueId}/item/{itemId}/media",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"queueId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"itemId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/parameters/11" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/200/content/application~1octet-stream" },declared:"application/octet-stream",range:crate::http::MediaRange::Concrete("application","octet-stream"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503" },status:crate::http::Status::Exact(503),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/octet-stream, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getDownloadQueueMedia once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_download_queue_media as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetDownloadQueueMedia)->std::result::Result<operation::GetDownloadQueueMediaSuccess,operation::GetDownloadQueueMediaError> {
///     client.get_download_queue_media(input).await
/// }
/// ```
pub async fn get_download_queue_media<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetDownloadQueueMedia)->std::result::Result<GetDownloadQueueMediaSuccess,GetDownloadQueueMediaError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetDownloadQueueMediaPathQueueIdCodec::encode_value(&input.queue_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/parameters/10" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::GetDownloadQueueMediaPathItemIdCodec::encode_value(&input.item_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/parameters/11" },e))?});
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/octet-stream",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetDownloadQueueMediaSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetDownloadQueueMediaError::Api(std::boxed::Box::new(GetDownloadQueueMediaApiError::Status401(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetDownloadQueueMediaError::Api(std::boxed::Box::new(GetDownloadQueueMediaApiError::Status404(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=GetDownloadQueueMediaStatus503Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503" },e))?;
            let data=crate::codecs::GetDownloadQueueMediaResponse503TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1downloadQueue~1{queueId}~1item~1{itemId}~1media/get/responses/503" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(GetDownloadQueueMediaError::Api(std::boxed::Box::new(GetDownloadQueueMediaApiError::Status503(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::get_download_queue_media as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::GetDownloadQueueMedia::new(\"0\".parse::<plex_api::JsonInteger>()?, \"32\".parse::<plex_api::JsonInteger>()?);\n    let response=client.get_download_queue_media(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
