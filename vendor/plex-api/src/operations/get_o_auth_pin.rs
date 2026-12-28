//! Poll the PIN status. Returns authToken when the user has linked the device.
//! OpenAPI operation: getOAuthPin. Source: file:///plex-api-spec.yaml#/paths/~1pins~1{pinId}/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetOAuthPin {
    /// The unique identifier of the pin. Sent in the path as &#96;pinId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1pins~1{pinId}/get/parameters/10
    pub pin_id:crate::models::GetOAuthPinPathPinId,
}
impl GetOAuthPin {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(pin_id:crate::models::GetOAuthPinPathPinId)->Self { Self{pin_id:pin_id,} }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetOAuthPinSuccess {
    /// HTTP 200 application/json. [`crate::models::GetOAuthPinResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1pins~1{pinId}/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::GetOAuthPinResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetOAuthPinApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1pins~1{pinId}/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1pins~1{pinId}/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl GetOAuthPinSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::GetOAuthPinResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::GetOAuthPinResponse200{self.into_response().data}
}
impl std::ops::Deref for GetOAuthPinSuccess{type Target=crate::http::ApiResponse<crate::models::GetOAuthPinResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetOAuthPinApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /pins/{pinId}",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /pins/{pinId}",response.status),}}}
impl GetOAuthPinApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for GetOAuthPinApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetOAuthPinError{Api(std::boxed::Box<GetOAuthPinApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetOAuthPinError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetOAuthPinError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetOAuthPinError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetOAuthPinError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getOAuthPin",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get" } },method:"GET",path_template:"/pins/{pinId}",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/servers/0" } }),template:"https://plex.tv/api/v2",name:std::option::Option::None,description:std::option::Option::None,variables:&[]}],security:crate::http::Security::NoAuth(crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/security" }),parameters:&[crate::http::Parameter {name:"pinId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getOAuthPin once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_o_auth_pin as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetOAuthPin)->std::result::Result<operation::GetOAuthPinSuccess,operation::GetOAuthPinError> {
///     client.get_o_auth_pin(input).await
/// }
/// ```
pub async fn get_o_auth_pin<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetOAuthPin)->std::result::Result<GetOAuthPinSuccess,GetOAuthPinError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetOAuthPinPathPinIdCodec::encode_value(&input.pin_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/parameters/10" },e))?});
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::GetOAuthPinResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetOAuthPinSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetOAuthPinError::Api(std::boxed::Box::new(GetOAuthPinApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1{pinId}/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetOAuthPinError::Api(std::boxed::Box::new(GetOAuthPinApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::get_o_auth_pin as operation;\n\npub async fn first_request(parameter_pin_id: plex_api::models::GetOAuthPinPathPinId)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::new())?;\n    let input=operation::GetOAuthPin::new(parameter_pin_id);\n    let response=client.get_o_auth_pin(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
