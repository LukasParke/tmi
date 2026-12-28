//! Accept a pending Plex friend, home, or server invitation.
//! OpenAPI operation: acceptInvite. Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct AcceptInvite {
    /// The pending invitation ID. Sent in the path as &#96;inviteId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/10
    pub invite_id:crate::models::AcceptInvitePathInviteId,
    /// Whether the invitation includes a friend relationship. Sent as the query parameter &#96;friend&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/11
    pub friend:crate::models::AcceptInviteQueryFriend,
    /// Whether the invitation includes Plex Home membership. Sent as the query parameter &#96;home&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/12
    pub home:crate::models::AcceptInviteQueryHome,
    /// Whether the invitation includes access to a shared server. Sent as the query parameter &#96;server&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/13
    pub server:crate::models::AcceptInviteQueryServer,
}
impl AcceptInvite {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(invite_id:crate::models::AcceptInvitePathInviteId,friend:crate::models::AcceptInviteQueryFriend,home:crate::models::AcceptInviteQueryHome,server:crate::models::AcceptInviteQueryServer)->Self { Self{invite_id:invite_id,friend:friend,home:home,server:server,} }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AcceptInviteSuccess {
    /// HTTP 200 application/xml. Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/responses/200
    Status200(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AcceptInviteApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1api~1invites~1requests~1{inviteId}/put/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl AcceptInviteSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<std::vec::Vec<u8>,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->std::vec::Vec<u8>{self.into_response().data}
}
impl std::ops::Deref for AcceptInviteSuccess{type Target=crate::http::ApiResponse<std::vec::Vec<u8>,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for AcceptInviteApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /api/invites/requests/{inviteId}",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /api/invites/requests/{inviteId}",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /api/invites/requests/{inviteId}",response.status),}}}
impl AcceptInviteApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for AcceptInviteApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum AcceptInviteError{Api(std::boxed::Box<AcceptInviteApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for AcceptInviteError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl AcceptInviteError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for AcceptInviteError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for AcceptInviteError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"acceptInvite",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put" } },method:"PUT",path_template:"/api/invites/requests/{inviteId}",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/servers/0" } }),template:"https://plex.tv",name:std::option::Option::None,description:std::option::Option::None,variables:&[]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"inviteId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"friend",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/11" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"home",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/12" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"server",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/13" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/200/content/application~1xml" },declared:"application/xml",range:crate::http::MediaRange::Concrete("application","xml"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/xml, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute acceptInvite once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::accept_invite as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::AcceptInvite)->std::result::Result<operation::AcceptInviteSuccess,operation::AcceptInviteError> {
///     client.accept_invite(input).await
/// }
/// ```
pub async fn accept_invite<T:crate::http::Transport>(client:&crate::http::Client<T>,input:AcceptInvite)->std::result::Result<AcceptInviteSuccess,AcceptInviteError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::AcceptInvitePathInviteIdCodec::encode_value(&input.invite_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/10" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::AcceptInviteQueryFriendCodec::encode_value(&input.friend).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/11" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::AcceptInviteQueryHomeCodec::encode_value(&input.home).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/12" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::AcceptInviteQueryServerCodec::encode_value(&input.server).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/parameters/13" },e))?});
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/xml",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(AcceptInviteSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(AcceptInviteError::Api(std::boxed::Box::new(AcceptInviteApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(AcceptInviteError::Api(std::boxed::Box::new(AcceptInviteApiError::Status401(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1api~1invites~1requests~1{inviteId}/put/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(AcceptInviteError::Api(std::boxed::Box::new(AcceptInviteApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::accept_invite as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::AcceptInvite::new(\"0\".parse::<plex_api::JsonInteger>()?, plex_api::models::BoolInt::Value1, plex_api::models::BoolInt::Value1, plex_api::models::BoolInt::Value1);\n    let response=client.accept_invite(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
