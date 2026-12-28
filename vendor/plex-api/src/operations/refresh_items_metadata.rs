//! Refresh a metadata item from the agent
//! OpenAPI operation: refreshItemsMetadata. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct RefreshItemsMetadata {
    /// Comma-separated list of IDs. Sent in the path as &#96;ids&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/10
    pub ids:crate::models::RefreshItemsMetadataPathIds,
    /// The identifier of the metadata agent to use. Sent as the query parameter &#96;agent&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/11
    pub agent:std::option::Option<crate::models::RefreshItemsMetadataQueryAgent>,
    /// The markUpdated. Sent as the query parameter &#96;markUpdated&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/12
    pub mark_updated:std::option::Option<crate::models::RefreshItemsMetadataQueryMarkUpdated>,
    /// Skip synchronous refresh. Sent as the query parameter &#96;skipRefresh&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/13
    pub skip_refresh:std::option::Option<crate::models::RefreshItemsMetadataQuerySkipRefresh>,
}
impl RefreshItemsMetadata {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(ids:crate::models::RefreshItemsMetadataPathIds)->Self { Self{ids:ids,agent:std::option::Option::None,mark_updated:std::option::Option::None,skip_refresh:std::option::Option::None,} }
    #[must_use]
    pub fn with_agent(mut self,value:crate::models::RefreshItemsMetadataQueryAgent)->Self{self.agent=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_mark_updated(mut self,value:crate::models::RefreshItemsMetadataQueryMarkUpdated)->Self{self.mark_updated=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_skip_refresh(mut self,value:crate::models::RefreshItemsMetadataQuerySkipRefresh)->Self{self.skip_refresh=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum RefreshItemsMetadataSuccess {
    /// HTTP 200 text/html. [`crate::models::Response200TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/responses/200
    Status200(crate::http::ApiResponse<crate::models::Response200TextHtml,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum RefreshItemsMetadataApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}~1refresh/put/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl RefreshItemsMetadataSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::Response200TextHtml,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::Response200TextHtml{self.into_response().data}
}
impl std::ops::Deref for RefreshItemsMetadataSuccess{type Target=crate::http::ApiResponse<crate::models::Response200TextHtml,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for RefreshItemsMetadataApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /library/metadata/{ids}/refresh",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /library/metadata/{ids}/refresh",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /library/metadata/{ids}/refresh",response.status),}}}
impl RefreshItemsMetadataApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for RefreshItemsMetadataApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum RefreshItemsMetadataError{Api(std::boxed::Box<RefreshItemsMetadataApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for RefreshItemsMetadataError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl RefreshItemsMetadataError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for RefreshItemsMetadataError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for RefreshItemsMetadataError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"refreshItemsMetadata",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put" } },method:"PUT",path_template:"/library/metadata/{ids}/refresh",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/security/0/token/0" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"ids",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"agent",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"markUpdated",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"skipRefresh",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/200/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute refreshItemsMetadata once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::refresh_items_metadata as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::RefreshItemsMetadata)->std::result::Result<operation::RefreshItemsMetadataSuccess,operation::RefreshItemsMetadataError> {
///     client.refresh_items_metadata(input).await
/// }
/// ```
pub async fn refresh_items_metadata<T:crate::http::Transport>(client:&crate::http::Client<T>,input:RefreshItemsMetadata)->std::result::Result<RefreshItemsMetadataSuccess,RefreshItemsMetadataError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::RefreshItemsMetadataPathIdsCodec::encode_value(&input.ids).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/10" },e))?});
    if let std::option::Option::Some(value)=&input.agent {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::RefreshItemsMetadataQueryAgentCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.mark_updated {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::RefreshItemsMetadataQueryMarkUpdatedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.skip_refresh {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::RefreshItemsMetadataQuerySkipRefreshCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/parameters/13" },e))?});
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
            let data=crate::codecs::Response200TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/200" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/200" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/200" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/200" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(RefreshItemsMetadataSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(RefreshItemsMetadataError::Api(std::boxed::Box::new(RefreshItemsMetadataApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(RefreshItemsMetadataError::Api(std::boxed::Box::new(RefreshItemsMetadataApiError::Status401(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}~1refresh/put/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(RefreshItemsMetadataError::Api(std::boxed::Box::new(RefreshItemsMetadataApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::refresh_items_metadata as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::RefreshItemsMetadata::new(\"x\".into());\n    let response=client.refresh_items_metadata(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
