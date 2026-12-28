//! Stream server events as server-sent events. The connection stays open, and a &#96;ping&#96; event with empty data keeps it alive.  Each event has the same content as a WebSocket message, without the envelope: the event's name is the notification type, and its data holds a single notification.
//! OpenAPI operation: getNotifications. Source: file:///plex-api-spec.yaml#/paths/~1:~1eventsource~1notifications/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetNotifications {
    /// Which event types to send, as a comma-separated list. All types except &#96;log&#96; are sent by default. For example: - &#96;filters=-log&#96;: All event types except logs (the default). - &#96;filters=playing,timeline&#96;: Only the &#96;playing&#96; and &#96;timeline&#96; event types. - &#96;filters=&#96;: All event types. - &#96;filters=-playing,timeline&#96;: All event types except &#96;playing&#96; and &#96;timeline&#96;. Sent as the query parameter &#96;filters&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1:~1eventsource~1notifications/get/parameters/10
    pub filters:std::option::Option<crate::models::GetNotificationsQueryFilters>,
}
impl GetNotifications {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{filters:std::option::Option::None,} }
    #[must_use]
    pub fn with_filters(mut self,value:crate::models::GetNotificationsQueryFilters)->Self{self.filters=std::option::Option::Some(value);self}
}
impl std::default::Default for GetNotifications{fn default()->Self{Self::new()}}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetNotificationsSuccess {
    /// HTTP 200 text/event-stream. Source: file:///plex-api-spec.yaml#/paths/~1:~1eventsource~1notifications/get/responses/200
    Status200(crate::http::ApiResponse<crate::http::ItemStream<crate::models::PathsEventsourceNotificationsGetResponses200ContentTextEventStreamItemSchema>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetNotificationsApiError {
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1:~1eventsource~1notifications/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl GetNotificationsSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::http::ItemStream<crate::models::PathsEventsourceNotificationsGetResponses200ContentTextEventStreamItemSchema>,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::http::ItemStream<crate::models::PathsEventsourceNotificationsGetResponses200ContentTextEventStreamItemSchema>{self.into_response().data}
}
impl std::ops::Deref for GetNotificationsSuccess{type Target=crate::http::ApiResponse<crate::http::ItemStream<crate::models::PathsEventsourceNotificationsGetResponses200ContentTextEventStreamItemSchema>,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetNotificationsApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /:/eventsource/notifications",response.status),}}}
impl GetNotificationsApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status401(response)=>response.status,}}
}
impl std::error::Error for GetNotificationsApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetNotificationsError{Api(std::boxed::Box<GetNotificationsApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetNotificationsError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetNotificationsError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetNotificationsError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetNotificationsError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getNotifications",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get" } },method:"GET",path_template:"/:/eventsource/notifications",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"filters",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:false,shape:crate::http::Shape::Array(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/200/content/text~1event-stream" },declared:"text/event-stream",range:crate::http::MediaRange::Concrete("text","event-stream"),parameters:&[],kind:crate::http::MediaKind::Stream}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"text/event-stream, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getNotifications once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_notifications as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetNotifications)->std::result::Result<operation::GetNotificationsSuccess,operation::GetNotificationsError> where T::Body:'static {
///     client.get_notifications(input).await
/// }
/// ```
pub async fn get_notifications<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetNotifications)->std::result::Result<GetNotificationsSuccess,GetNotificationsError> where T::Body:'static{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.filters {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetNotificationsQueryFiltersCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/parameters/10" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let selected=match exchange.selection(){std::result::Result::Ok(value)=>value,std::result::Result::Err(_)=>{let raw=exchange.read().await?;let failure=raw.selection(&OPERATION).expect_err("unmatched response");return std::result::Result::Err(failure.into());}};
    if selected.response==0&&selected.media==std::option::Option::Some(0) {
        let status=exchange.status;
        let typed_headers=();
        let response=exchange.into_item_response(crate::codecs::PathsEventsourceNotificationsGetResponses200ContentTextEventStreamItemSchemaCodec::decode_value,crate::http::Framing::ServerSentEvents,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/200/content/text~1event-stream/itemSchema" },1048576,"text/event-stream",typed_headers,OPERATION.responses[0].links);
        return {let _=status;std::result::Result::Ok(GetNotificationsSuccess::Status200(response))};
    }
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1:~1eventsource~1notifications/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetNotificationsError::Api(std::boxed::Box::new(GetNotificationsApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn get_notifications_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<GetNotificationsSuccess,GetNotificationsError> where T::Body:'static{get_notifications(client,GetNotifications::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.get_notifications_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
