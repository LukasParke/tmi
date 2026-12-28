//! Get all subscriptions and potentially the grabs too
//! OpenAPI operation: getAllSubscriptions. Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetAllSubscriptions {
    /// Indicates whether the active grabs should be included as well. Sent as the query parameter &#96;includeGrabs&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/parameters/10
    pub include_grabs:std::option::Option<crate::models::GetAllSubscriptionsQueryIncludeGrabs>,
    /// Compute the storage of recorded items desired by this subscription. Sent as the query parameter &#96;includeStorage&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/parameters/11
    pub include_storage:std::option::Option<crate::models::GetAllSubscriptionsQueryIncludeStorage>,
    /// Pagination start offset. Sent as the query parameter &#96;X-Plex-Container-Start&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/parameters/12
    pub x_plex_container_start:std::option::Option<crate::models::GetAllSubscriptionsQueryXPlexContainerStart>,
    /// Pagination page size. Sent as the query parameter &#96;X-Plex-Container-Size&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/parameters/13
    pub x_plex_container_size:std::option::Option<crate::models::GetAllSubscriptionsQueryXPlexContainerSize>,
}
impl GetAllSubscriptions {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{include_grabs:std::option::Option::None,include_storage:std::option::Option::None,x_plex_container_start:std::option::Option::None,x_plex_container_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_include_grabs(mut self,value:crate::models::GetAllSubscriptionsQueryIncludeGrabs)->Self{self.include_grabs=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_storage(mut self,value:crate::models::GetAllSubscriptionsQueryIncludeStorage)->Self{self.include_storage=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::GetAllSubscriptionsQueryXPlexContainerStart)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_size(mut self,value:crate::models::GetAllSubscriptionsQueryXPlexContainerSize)->Self{self.x_plex_container_size=std::option::Option::Some(value);self}
}
impl std::default::Default for GetAllSubscriptions{fn default()->Self{Self::new()}}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct GetAllSubscriptionsStatus200Headers {
    /// Wire header X-Plex-Container-Start. Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Start
    pub x_plex_container_start:std::option::Option<crate::models::GetAllSubscriptionsResponse200HeaderXPlexContainerStart>,
    /// Wire header X-Plex-Container-Total-Size. Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Total-Size
    pub x_plex_container_total_size:std::option::Option<crate::models::GetAllSubscriptionsResponse200HeaderXPlexContainerTotalSize>,
}
impl GetAllSubscriptionsStatus200Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_total_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::GetAllSubscriptionsResponse200HeaderXPlexContainerStart)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_total_size(mut self,value:crate::models::GetAllSubscriptionsResponse200HeaderXPlexContainerTotalSize)->Self{self.x_plex_container_total_size=std::option::Option::Some(value);self}
}
impl std::default::Default for GetAllSubscriptionsStatus200Headers{fn default()->Self{Self::new()}}
impl GetAllSubscriptionsStatus200Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.x_plex_container_start {
        let value=crate::codecs::GetAllSubscriptionsResponse200HeaderXPlexContainerStartCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Start".into(),text.into_bytes()));
        }
        if let std::option::Option::Some(value)=&self.x_plex_container_total_size {
        let value=crate::codecs::GetAllSubscriptionsResponse200HeaderXPlexContainerTotalSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Total-Size".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let x_plex_container_start=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetAllSubscriptionsResponse200HeaderXPlexContainerStartCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let x_plex_container_total_size=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetAllSubscriptionsResponse200HeaderXPlexContainerTotalSizeCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        std::result::Result::Ok(Self{x_plex_container_start,x_plex_container_total_size})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetAllSubscriptionsSuccess {
    /// HTTP 200 application/json. [`crate::models::GetAllSubscriptionsResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::GetAllSubscriptionsResponse200,GetAllSubscriptionsStatus200Headers>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetAllSubscriptionsApiError {
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 403 text/html. [`crate::models::GetAllSubscriptionsResponse403TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1media~1subscriptions/get/responses/403
    Status403(crate::http::ApiResponse<crate::models::GetAllSubscriptionsResponse403TextHtml,()>),
}
impl GetAllSubscriptionsSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::GetAllSubscriptionsResponse200,GetAllSubscriptionsStatus200Headers>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::GetAllSubscriptionsResponse200{self.into_response().data}
}
impl std::ops::Deref for GetAllSubscriptionsSuccess{type Target=crate::http::ApiResponse<crate::models::GetAllSubscriptionsResponse200,GetAllSubscriptionsStatus200Headers>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetAllSubscriptionsApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /media/subscriptions",response.status),Self::Status403(response)=>write!(f,"{}: the server answered with HTTP {}","GET /media/subscriptions",response.status),}}}
impl GetAllSubscriptionsApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status401(response)=>response.status,Self::Status403(response)=>response.status,}}
}
impl std::error::Error for GetAllSubscriptionsApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetAllSubscriptionsError{Api(std::boxed::Box<GetAllSubscriptionsApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetAllSubscriptionsError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetAllSubscriptionsError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetAllSubscriptionsError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetAllSubscriptionsError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getAllSubscriptions",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get" } },method:"GET",path_template:"/media/subscriptions",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"includeGrabs",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeStorage",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"X-Plex-Container-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/403" },status:crate::http::Status::Exact(403),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/403/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getAllSubscriptions once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_all_subscriptions as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetAllSubscriptions)->std::result::Result<operation::GetAllSubscriptionsSuccess,operation::GetAllSubscriptionsError> {
///     client.get_all_subscriptions(input).await
/// }
/// ```
pub async fn get_all_subscriptions<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetAllSubscriptions)->std::result::Result<GetAllSubscriptionsSuccess,GetAllSubscriptionsError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.include_grabs {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetAllSubscriptionsQueryIncludeGrabsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_storage {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::GetAllSubscriptionsQueryIncludeStorageCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_container_start {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::GetAllSubscriptionsQueryXPlexContainerStartCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_container_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::GetAllSubscriptionsQueryXPlexContainerSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/parameters/13" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=GetAllSubscriptionsStatus200Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200" },e))?;
            let data=crate::codecs::GetAllSubscriptionsResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetAllSubscriptionsSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetAllSubscriptionsError::Api(std::boxed::Box::new(GetAllSubscriptionsApiError::Status401(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::GetAllSubscriptionsResponse403TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/403" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/403" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/403" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1media~1subscriptions/get/responses/403" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetAllSubscriptionsError::Api(std::boxed::Box::new(GetAllSubscriptionsApiError::Status403(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn get_all_subscriptions_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<GetAllSubscriptionsSuccess,GetAllSubscriptionsError>{get_all_subscriptions(client,GetAllSubscriptions::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.get_all_subscriptions_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
