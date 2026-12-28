//! Transcode an image, possibly changing format or size
//! OpenAPI operation: transcodeImage. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct TranscodeImage {
    /// The source URL for the image to transcode. Note, if this URL requires a token such as &#96;X-Plex-Token&#96;, it should be given as a query parameter to this url. Sent as the query parameter &#96;url&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/10
    pub url:std::option::Option<crate::models::TranscodeImageQueryUrl>,
    /// The output format for the image; defaults to jpg. Sent as the query parameter &#96;format&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/11
    pub format:std::option::Option<crate::models::TranscodeImageQueryFormat>,
    /// The desired width of the output image. Sent as the query parameter &#96;width&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/12
    pub width:std::option::Option<crate::models::TranscodeImageQueryWidth>,
    /// The desired height of the output image. Sent as the query parameter &#96;height&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/13
    pub height:std::option::Option<crate::models::TranscodeImageQueryHeight>,
    /// The desired quality of the output. -1 means the highest quality. Defaults to -1. Sent as the query parameter &#96;quality&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/14
    pub quality:std::option::Option<crate::models::TranscodeImageQueryQuality>,
    /// The background color to apply before painting the image. Only really applicable if image has transparency. Defaults to none. Sent as the query parameter &#96;background&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/15
    pub background:std::option::Option<crate::models::TranscodeImageQueryBackground>,
    /// Indicates if image should be upscaled to the desired width/height. Defaults to false. Sent as the query parameter &#96;upscale&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/16
    pub upscale:std::option::Option<crate::models::TranscodeImageQueryUpscale>,
    /// Indicates if image should be scaled to fit the smaller dimension. By default (false) the image is scaled to fit within the width/height specified but if this parameter is true, it will allow overflowing one dimension to fit the other. Essentially it is making the width/height minimum sizes of the image or sizing the image to fill the entire width/height even if it overflows one dimension. Sent as the query parameter &#96;minSize&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/17
    pub min_size:std::option::Option<crate::models::TranscodeImageQueryMinSize>,
    /// Obey the rotation values specified in EXIF data. Defaults to true. Sent as the query parameter &#96;rotate&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/18
    pub rotate:std::option::Option<crate::models::TranscodeImageQueryRotate>,
    /// Apply a blur to the image, Defaults to 0 (none). Sent as the query parameter &#96;blur&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/19
    pub blur:std::option::Option<crate::models::TranscodeImageQueryBlur>,
    /// Scale the image saturation by the specified percentage. Defaults to 100. Sent as the query parameter &#96;saturation&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/20
    pub saturation:std::option::Option<crate::models::TranscodeImageQuerySaturation>,
    /// Render the image at the specified opacity percentage. Defaults to 100. Sent as the query parameter &#96;opacity&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/21
    pub opacity:std::option::Option<crate::models::TranscodeImageQueryOpacity>,
    /// Use the specified chroma subsambling. - 0: 411 - 1: 420 - 2: 422 - 3: 444 Defaults to 3 (444). Sent as the query parameter &#96;chromaSubsampling&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/22
    pub chroma_subsampling:std::option::Option<crate::models::TranscodeImageQueryChromaSubsampling>,
    /// The color to blend with the image. Defaults to none. Sent as the query parameter &#96;blendColor&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/parameters/23
    pub blend_color:std::option::Option<crate::models::TranscodeImageQueryBlendColor>,
}
impl TranscodeImage {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{url:std::option::Option::None,format:std::option::Option::None,width:std::option::Option::None,height:std::option::Option::None,quality:std::option::Option::None,background:std::option::Option::None,upscale:std::option::Option::None,min_size:std::option::Option::None,rotate:std::option::Option::None,blur:std::option::Option::None,saturation:std::option::Option::None,opacity:std::option::Option::None,chroma_subsampling:std::option::Option::None,blend_color:std::option::Option::None,} }
    #[must_use]
    pub fn with_url(mut self,value:crate::models::TranscodeImageQueryUrl)->Self{self.url=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_format(mut self,value:crate::models::TranscodeImageQueryFormat)->Self{self.format=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_width(mut self,value:crate::models::TranscodeImageQueryWidth)->Self{self.width=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_height(mut self,value:crate::models::TranscodeImageQueryHeight)->Self{self.height=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_quality(mut self,value:crate::models::TranscodeImageQueryQuality)->Self{self.quality=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_background(mut self,value:crate::models::TranscodeImageQueryBackground)->Self{self.background=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_upscale(mut self,value:crate::models::TranscodeImageQueryUpscale)->Self{self.upscale=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_min_size(mut self,value:crate::models::TranscodeImageQueryMinSize)->Self{self.min_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_rotate(mut self,value:crate::models::TranscodeImageQueryRotate)->Self{self.rotate=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_blur(mut self,value:crate::models::TranscodeImageQueryBlur)->Self{self.blur=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_saturation(mut self,value:crate::models::TranscodeImageQuerySaturation)->Self{self.saturation=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_opacity(mut self,value:crate::models::TranscodeImageQueryOpacity)->Self{self.opacity=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_chroma_subsampling(mut self,value:crate::models::TranscodeImageQueryChromaSubsampling)->Self{self.chroma_subsampling=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_blend_color(mut self,value:crate::models::TranscodeImageQueryBlendColor)->Self{self.blend_color=std::option::Option::Some(value);self}
}
impl std::default::Default for TranscodeImage{fn default()->Self{Self::new()}}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum TranscodeImageSuccess {
    /// HTTP 200 image/jpeg. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/responses/200
    Status200ImageJpeg(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
    /// HTTP 200 image/png. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/responses/200
    Status200ImagePng(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
    /// HTTP 200 image/x-portable-pixmap. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/responses/200
    Status200ImageXPortablePixmap(crate::http::ApiResponse<std::vec::Vec<u8>,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum TranscodeImageApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 403 text/html. [`crate::models::Response403TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/responses/403
    Status403(crate::http::ApiResponse<crate::models::Response403TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1photo~1:~1transcode/get/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl std::fmt::Display for TranscodeImageApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /photo/:/transcode",response.status),Self::Status403(response)=>write!(f,"{}: the server answered with HTTP {}","GET /photo/:/transcode",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","GET /photo/:/transcode",response.status),}}}
impl TranscodeImageApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status403(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for TranscodeImageApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum TranscodeImageError{Api(std::boxed::Box<TranscodeImageApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for TranscodeImageError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl TranscodeImageError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for TranscodeImageError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for TranscodeImageError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"transcodeImage",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get" } },method:"GET",path_template:"/photo/:/transcode",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"url",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"format",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"width",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"height",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"quality",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"background",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"upscale",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"minSize",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"rotate",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"blur",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"saturation",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"opacity",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"chromaSubsampling",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"blendColor",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200/content/image~1jpeg" },declared:"image/jpeg",range:crate::http::MediaRange::Concrete("image","jpeg"),parameters:&[],kind:crate::http::MediaKind::Binary},crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200/content/image~1png" },declared:"image/png",range:crate::http::MediaRange::Concrete("image","png"),parameters:&[],kind:crate::http::MediaKind::Binary},crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200/content/image~1x-portable-pixmap" },declared:"image/x-portable-pixmap",range:crate::http::MediaRange::Concrete("image","x-portable-pixmap"),parameters:&[],kind:crate::http::MediaKind::Binary}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/403" },status:crate::http::Status::Exact(403),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/403/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"image/jpeg, image/png, image/x-portable-pixmap, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute transcodeImage once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::transcode_image as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::TranscodeImage)->std::result::Result<operation::TranscodeImageSuccess,operation::TranscodeImageError> {
///     client.transcode_image(input).await
/// }
/// ```
pub async fn transcode_image<T:crate::http::Transport>(client:&crate::http::Client<T>,input:TranscodeImage)->std::result::Result<TranscodeImageSuccess,TranscodeImageError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.url {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::TranscodeImageQueryUrlCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.format {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::TranscodeImageQueryFormatCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.width {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::TranscodeImageQueryWidthCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.height {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::TranscodeImageQueryHeightCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.quality {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::TranscodeImageQueryQualityCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.background {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::TranscodeImageQueryBackgroundCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.upscale {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::TranscodeImageQueryUpscaleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.min_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::TranscodeImageQueryMinSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.rotate {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::TranscodeImageQueryRotateCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.blur {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::TranscodeImageQueryBlurCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.saturation {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::TranscodeImageQuerySaturationCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.opacity {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::TranscodeImageQueryOpacityCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.chroma_subsampling {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::TranscodeImageQueryChromaSubsamplingCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.blend_color {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::TranscodeImageQueryBlendColorCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/parameters/23" },e))?});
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
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"image/jpeg",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(TranscodeImageSuccess::Status200ImageJpeg(response))}
        },
        (0,std::option::Option::Some(1),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"image/png",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(TranscodeImageSuccess::Status200ImagePng(response))}
        },
        (0,std::option::Option::Some(2),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::http::checked_bytes(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },&raw.body,raw.limits.response.min(33554432)).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"image/x-portable-pixmap",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(TranscodeImageSuccess::Status200ImageXPortablePixmap(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(TranscodeImageError::Api(std::boxed::Box::new(TranscodeImageApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response403TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/403" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/403" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/403" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/403" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(TranscodeImageError::Api(std::boxed::Box::new(TranscodeImageApiError::Status403(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1photo~1:~1transcode/get/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(TranscodeImageError::Api(std::boxed::Box::new(TranscodeImageApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn transcode_image_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<TranscodeImageSuccess,TranscodeImageError>{transcode_image(client,TranscodeImage::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.transcode_image_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
