//! Get a stream (such as a sidecar subtitle stream)
//! OpenAPI operation: getStream. Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetStream {
    /// The id of the stream. Sent in the path as &#96;streamId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/10
    pub stream_id:crate::models::GetStreamPathStreamId,
    /// The extension of the stream. Required to fetch the &#96;sub&#96; portion of &#96;idx&#96;/&#96;sub&#96; subtitles. Sent in the path as &#96;ext&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/11
    pub ext:crate::models::GetStreamPathExt,
    /// The requested encoding for the subtitle (only used for text subtitles). Sent as the query parameter &#96;encoding&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/12
    pub encoding:std::option::Option<crate::models::GetStreamQueryEncoding>,
    /// The requested format for the subtitle to convert the subtitles to (only used for text subtitles). Sent as the query parameter &#96;format&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/13
    pub format:std::option::Option<crate::models::GetStreamQueryFormat>,
    /// Whether the server should attempt to automatically adjust the subtitle timestamps to match the media. Sent as the query parameter &#96;autoAdjustSubtitle&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/14
    pub auto_adjust_subtitle:std::option::Option<crate::models::GetStreamQueryAutoAdjustSubtitle>,
}
impl GetStream {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(stream_id:crate::models::GetStreamPathStreamId,ext:crate::models::GetStreamPathExt)->Self { Self{stream_id:stream_id,ext:ext,encoding:std::option::Option::None,format:std::option::Option::None,auto_adjust_subtitle:std::option::Option::None,} }
    #[must_use]
    pub fn with_encoding(mut self,value:crate::models::GetStreamQueryEncoding)->Self{self.encoding=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_format(mut self,value:crate::models::GetStreamQueryFormat)->Self{self.format=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_auto_adjust_subtitle(mut self,value:crate::models::GetStreamQueryAutoAdjustSubtitle)->Self{self.auto_adjust_subtitle=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetStreamSuccess {
    /// HTTP 200 application/octet-stream. Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/responses/200
    Status200(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetStreamApiError {
    /// HTTP 403 text/html. [`crate::models::GetStreamResponse403TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403
    Status403(crate::http::ApiResponse<crate::models::GetStreamResponse403TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::GetStreamResponse404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404
    Status404(crate::http::ApiResponse<crate::models::GetStreamResponse404TextHtml,()>),
    /// HTTP 501 text/html. [`crate::models::GetStreamResponse501TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501
    Status501(crate::http::ApiResponse<crate::models::GetStreamResponse501TextHtml,()>),
}
impl GetStreamSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<std::vec::Vec<u8>,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->std::vec::Vec<u8>{self.into_response().data}
}
impl std::ops::Deref for GetStreamSuccess{type Target=crate::http::ApiResponse<std::vec::Vec<u8>,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetStreamApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status403(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/streams/{streamId}.{ext}",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/streams/{streamId}.{ext}",response.status),Self::Status501(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/streams/{streamId}.{ext}",response.status),}}}
impl GetStreamApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status403(response)=>response.status,Self::Status404(response)=>response.status,Self::Status501(response)=>response.status,}}
}
impl std::error::Error for GetStreamApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetStreamError{Api(std::boxed::Box<GetStreamApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetStreamError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetStreamError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetStreamError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetStreamError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getStream",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get" } },method:"GET",path_template:"/library/streams/{streamId}.{ext}",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"streamId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"ext",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/11" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"encoding",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"format",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"autoAdjustSubtitle",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/200/content/application~1octet-stream" },declared:"application/octet-stream",range:crate::http::MediaRange::Concrete("application","octet-stream"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403" },status:crate::http::Status::Exact(403),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501" },status:crate::http::Status::Exact(501),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/octet-stream, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getStream once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_stream as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetStream)->std::result::Result<operation::GetStreamSuccess,operation::GetStreamError> {
///     client.get_stream(input).await
/// }
/// ```
pub async fn get_stream<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetStream)->std::result::Result<GetStreamSuccess,GetStreamError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetStreamPathStreamIdCodec::encode_value(&input.stream_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/10" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::GetStreamPathExtCodec::encode_value(&input.ext).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/11" },e))?});
    if let std::option::Option::Some(value)=&input.encoding {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::GetStreamQueryEncodingCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.format {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::GetStreamQueryFormatCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.auto_adjust_subtitle {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::GetStreamQueryAutoAdjustSubtitleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/parameters/14" },e))?});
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
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/octet-stream",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetStreamSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::GetStreamResponse403TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/403" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetStreamError::Api(std::boxed::Box::new(GetStreamApiError::Status403(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::GetStreamResponse404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetStreamError::Api(std::boxed::Box::new(GetStreamApiError::Status404(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::GetStreamResponse501TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1streams~1{streamId}.{ext}/get/responses/501" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(GetStreamError::Api(std::boxed::Box::new(GetStreamApiError::Status501(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::get_stream as operation;\n\npub async fn first_request(api_key: String, parameter_stream_id: plex_api::models::GetStreamPathStreamId, parameter_ext: plex_api::models::GetStreamPathExt)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::GetStream::new(parameter_stream_id, parameter_ext);\n    let response=client.get_stream(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
