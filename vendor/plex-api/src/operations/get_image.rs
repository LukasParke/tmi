//! Retrieves a server-side generated UltraBlur image based on the provided color inputs. Clients should always call this via the photo transcoder endpoint.
//! OpenAPI operation: getImage. Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetImage {
    /// The base color (hex) for the top left quadrant. Sent as the query parameter &#96;topLeft&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/10
    pub top_left:crate::models::GetImageQueryTopLeft,
    /// The base color (hex) for the top right quadrant. Sent as the query parameter &#96;topRight&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/11
    pub top_right:crate::models::GetImageQueryTopRight,
    /// The base color (hex) for the bottom right quadrant. Sent as the query parameter &#96;bottomRight&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/12
    pub bottom_right:crate::models::GetImageQueryBottomRight,
    /// The base color (hex) for the bottom left quadrant. Sent as the query parameter &#96;bottomLeft&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/13
    pub bottom_left:crate::models::GetImageQueryBottomLeft,
    /// Width in pixels for the image. Sent as the query parameter &#96;width&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/14
    pub width:std::option::Option<crate::models::GetImageQueryWidth>,
    /// Height in pixels for the image. Sent as the query parameter &#96;height&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/15
    pub height:std::option::Option<crate::models::GetImageQueryHeight>,
    /// Whether to add noise to the ouput image. Noise can reduce color banding with the gradients. Image sizes with noise will be larger. Sent as the query parameter &#96;noise&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/parameters/16
    pub noise:std::option::Option<crate::models::GetImageQueryNoise>,
}
impl GetImage {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(top_left:crate::models::GetImageQueryTopLeft,top_right:crate::models::GetImageQueryTopRight,bottom_right:crate::models::GetImageQueryBottomRight,bottom_left:crate::models::GetImageQueryBottomLeft)->Self { Self{top_left:top_left,top_right:top_right,bottom_right:bottom_right,bottom_left:bottom_left,width:std::option::Option::None,height:std::option::Option::None,noise:std::option::Option::None,} }
    #[must_use]
    pub fn with_width(mut self,value:crate::models::GetImageQueryWidth)->Self{self.width=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_height(mut self,value:crate::models::GetImageQueryHeight)->Self{self.height=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_noise(mut self,value:crate::models::GetImageQueryNoise)->Self{self.noise=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetImageSuccess {
    /// HTTP 200 image/png. Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/responses/200
    Status200(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetImageApiError {
    /// HTTP 400 text/html. [`crate::models::GetImageResponse400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1services~1ultrablur~1image/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::GetImageResponse400TextHtml,()>),
}
impl GetImageSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<std::vec::Vec<u8>,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->std::vec::Vec<u8>{self.into_response().data}
}
impl std::ops::Deref for GetImageSuccess{type Target=crate::http::ApiResponse<std::vec::Vec<u8>,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetImageApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /services/ultrablur/image",response.status),}}}
impl GetImageApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,}}
}
impl std::error::Error for GetImageApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetImageError{Api(std::boxed::Box<GetImageApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetImageError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetImageError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetImageError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetImageError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getImage",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get" } },method:"GET",path_template:"/services/ultrablur/image",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"topLeft",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"topRight",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"bottomRight",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"bottomLeft",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"width",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"height",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"noise",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/200/content/image~1png" },declared:"image/png",range:crate::http::MediaRange::Concrete("image","png"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"image/png, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getImage once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_image as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetImage)->std::result::Result<operation::GetImageSuccess,operation::GetImageError> {
///     client.get_image(input).await
/// }
/// ```
pub async fn get_image<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetImage)->std::result::Result<GetImageSuccess,GetImageError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetImageQueryTopLeftCodec::encode_value(&input.top_left).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/10" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::GetImageQueryTopRightCodec::encode_value(&input.top_right).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/11" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::GetImageQueryBottomRightCodec::encode_value(&input.bottom_right).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/12" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::GetImageQueryBottomLeftCodec::encode_value(&input.bottom_left).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/13" },e))?});
    if let std::option::Option::Some(value)=&input.width {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::GetImageQueryWidthCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.height {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::GetImageQueryHeightCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.noise {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::GetImageQueryNoiseCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/parameters/16" },e))?});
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
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"image/png",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetImageSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::GetImageResponse400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1services~1ultrablur~1image/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetImageError::Api(std::boxed::Box::new(GetImageApiError::Status400(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::get_image as operation;\n\npub async fn first_request(api_key: String, parameter_top_left: plex_api::models::GetImageQueryTopLeft, parameter_top_right: plex_api::models::GetImageQueryTopRight, parameter_bottom_right: plex_api::models::GetImageQueryBottomRight, parameter_bottom_left: plex_api::models::GetImageQueryBottomLeft)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::GetImage::new(parameter_top_left, parameter_top_right, parameter_bottom_right, parameter_bottom_left);\n    let response=client.get_image(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
