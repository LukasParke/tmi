//! Create a collection in the library
//! OpenAPI operation: createCollection. Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct CreateCollection {
    /// The title to filter by or assign. Sent as the query parameter &#96;title&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/parameters/10
    pub title:std::option::Option<crate::models::TitleParameter>,
    /// Whether this is a smart collection/playlist. Sent as the query parameter &#96;smart&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/parameters/11
    pub smart:std::option::Option<crate::models::SmartParameter>,
    /// The type of media to retrieve or filter by. 1 = movie 2 = show 3 = season 4 = episode 5 = trailer 7 = person 8 = artist 9 = album 10 = track 12 = clip 13 = photo 14 = photoalbum 15 = playlist 16 = playlistfolder 18 = collection E.g. A movie library will not return anything with type 3 as there are no seasons for movie libraries. Sent as the query parameter &#96;type&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/parameters/12
    pub type_:std::option::Option<crate::models::TypeParameter>,
    /// The section where this collection will be created. Sent as the query parameter &#96;sectionId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/parameters/13
    pub section_id:crate::models::CreateCollectionQuerySectionId,
    /// The URI for processing the smart collection. Required for a smart collection. Sent as the query parameter &#96;uri&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/parameters/14
    pub uri:std::option::Option<crate::models::CreateCollectionQueryUri>,
}
impl CreateCollection {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(section_id:crate::models::CreateCollectionQuerySectionId)->Self { Self{title:std::option::Option::None,smart:std::option::Option::None,type_:std::option::Option::None,section_id:section_id,uri:std::option::Option::None,} }
    #[must_use]
    pub fn with_title(mut self,value:crate::models::TitleParameter)->Self{self.title=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_smart(mut self,value:crate::models::SmartParameter)->Self{self.smart=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_type_(mut self,value:crate::models::TypeParameter)->Self{self.type_=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_uri(mut self,value:crate::models::CreateCollectionQueryUri)->Self{self.uri=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum CreateCollectionSuccess {
    /// HTTP 200 application/json. [`crate::models::CreateCollectionResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/responses/200
    Status200(crate::http::ApiResponse<crate::models::CreateCollectionResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum CreateCollectionApiError {
    /// HTTP 400 text/html. [`crate::models::CreateCollectionResponse400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1collections/post/responses/400
    Status400(crate::http::ApiResponse<crate::models::CreateCollectionResponse400TextHtml,()>),
}
impl CreateCollectionSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::CreateCollectionResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::CreateCollectionResponse200{self.into_response().data}
}
impl std::ops::Deref for CreateCollectionSuccess{type Target=crate::http::ApiResponse<crate::models::CreateCollectionResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for CreateCollectionApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","POST /library/collections",response.status),}}}
impl CreateCollectionApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,}}
}
impl std::error::Error for CreateCollectionApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum CreateCollectionError{Api(std::boxed::Box<CreateCollectionApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for CreateCollectionError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl CreateCollectionError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for CreateCollectionError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for CreateCollectionError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"createCollection",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post" } },method:"POST",path_template:"/library/collections",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"title",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"smart",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"type",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"sectionId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/13" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"uri",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute createCollection once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::create_collection as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::CreateCollection)->std::result::Result<operation::CreateCollectionSuccess,operation::CreateCollectionError> {
///     client.create_collection(input).await
/// }
/// ```
pub async fn create_collection<T:crate::http::Transport>(client:&crate::http::Client<T>,input:CreateCollection)->std::result::Result<CreateCollectionSuccess,CreateCollectionError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.title {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::TitleParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.smart {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::SmartParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.type_ {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::TypeParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/12" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::CreateCollectionQuerySectionIdCodec::encode_value(&input.section_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/13" },e))?});
    if let std::option::Option::Some(value)=&input.uri {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::CreateCollectionQueryUriCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/parameters/14" },e))?});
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
            let data=crate::codecs::CreateCollectionResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(CreateCollectionSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::CreateCollectionResponse400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1collections/post/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(CreateCollectionError::Api(std::boxed::Box::new(CreateCollectionApiError::Status400(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::create_collection as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::CreateCollection::new(\"x\".into());\n    let response=client.create_collection(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
