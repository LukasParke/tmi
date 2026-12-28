//! Get legacy published server connections (XML).
//! OpenAPI operation: getLegacyResources. Source: file:///plex-api-spec.yaml#/paths/~1api~1resources/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetLegacyResources {
}
impl GetLegacyResources {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{} }
}
impl std::default::Default for GetLegacyResources{fn default()->Self{Self::new()}}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetLegacyResourcesSuccess {
    /// HTTP 200 application/xml. Source: file:///plex-api-spec.yaml#/paths/~1api~1resources/get/responses/200
    Status200(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetLegacyResourcesApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1api~1resources/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1api~1resources/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl GetLegacyResourcesSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<std::vec::Vec<u8>,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->std::vec::Vec<u8>{self.into_response().data}
}
impl std::ops::Deref for GetLegacyResourcesSuccess{type Target=crate::http::ApiResponse<std::vec::Vec<u8>,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetLegacyResourcesApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /api/resources",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /api/resources",response.status),}}}
impl GetLegacyResourcesApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for GetLegacyResourcesApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetLegacyResourcesError{Api(std::boxed::Box<GetLegacyResourcesApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetLegacyResourcesError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetLegacyResourcesError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetLegacyResourcesError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetLegacyResourcesError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getLegacyResources",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get" } },method:"GET",path_template:"/api/resources",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/servers/0" } }),template:"https://plex.tv/api",name:std::option::Option::None,description:std::option::Option::None,variables:&[]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/200/content/application~1xml" },declared:"application/xml",range:crate::http::MediaRange::Concrete("application","xml"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/xml, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getLegacyResources once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_legacy_resources as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetLegacyResources)->std::result::Result<operation::GetLegacyResourcesSuccess,operation::GetLegacyResourcesError> {
///     client.get_legacy_resources(input).await
/// }
/// ```
pub async fn get_legacy_resources<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetLegacyResources)->std::result::Result<GetLegacyResourcesSuccess,GetLegacyResourcesError>{
    let limits=client.limits(&OPERATION)?;
    let _=input;
    let parameters=std::vec::Vec::new();
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/xml",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetLegacyResourcesSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetLegacyResourcesError::Api(std::boxed::Box::new(GetLegacyResourcesApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1resources/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetLegacyResourcesError::Api(std::boxed::Box::new(GetLegacyResourcesApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn get_legacy_resources_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<GetLegacyResourcesSuccess,GetLegacyResourcesError>{get_legacy_resources(client,GetLegacyResources::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.get_legacy_resources_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
