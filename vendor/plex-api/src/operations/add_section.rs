//! Add a new library section to the server
//! OpenAPI operation: addSection. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct AddSection {
    /// The name of the new section. Sent as the query parameter &#96;name&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/10
    pub name:crate::models::AddSectionQueryName,
    /// The type of library section. Sent as the query parameter &#96;type&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/11
    pub type_:crate::models::AddSectionQueryType,
    /// The scanner this section should use. Sent as the query parameter &#96;scanner&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/12
    pub scanner:std::option::Option<crate::models::AddSectionQueryScanner>,
    /// The agent this section should use for metadata. Sent as the query parameter &#96;agent&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/13
    pub agent:crate::models::AddSectionQueryAgent,
    /// The agent group id for this section. Sent as the query parameter &#96;metadataAgentProviderGroupId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/14
    pub metadata_agent_provider_group_id:std::option::Option<crate::models::AddSectionQueryMetadataAgentProviderGroupId>,
    /// The language of this section. Sent as the query parameter &#96;language&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/15
    pub language:crate::models::AddSectionQueryLanguage,
    /// Folder on the server that holds the media. Repeat the parameter to add several. Sent as the query parameter &#96;location&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/16
    pub location:crate::models::AddSectionQueryLocation,
    /// The preferences for this section. Sent as the query parameter &#96;prefs&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/17
    pub prefs:std::option::Option<crate::models::AddSectionQueryPrefs>,
    /// If set, paths are relative to &#96;Media Upload&#96; path. Sent as the query parameter &#96;relative&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/18
    pub relative:std::option::Option<crate::models::AddSectionQueryRelative>,
    /// If set, import media from iTunes. Sent as the query parameter &#96;importFromiTunes&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/parameters/19
    pub import_fromi_tunes:std::option::Option<crate::models::AddSectionQueryImportFromiTunes>,
}
impl AddSection {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(name:crate::models::AddSectionQueryName,type_:crate::models::AddSectionQueryType,agent:crate::models::AddSectionQueryAgent,language:crate::models::AddSectionQueryLanguage,location:crate::models::AddSectionQueryLocation)->Self { Self{name:name,type_:type_,scanner:std::option::Option::None,agent:agent,metadata_agent_provider_group_id:std::option::Option::None,language:language,location:location,prefs:std::option::Option::None,relative:std::option::Option::None,import_fromi_tunes:std::option::Option::None,} }
    #[must_use]
    pub fn with_scanner(mut self,value:crate::models::AddSectionQueryScanner)->Self{self.scanner=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_metadata_agent_provider_group_id(mut self,value:crate::models::AddSectionQueryMetadataAgentProviderGroupId)->Self{self.metadata_agent_provider_group_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_prefs(mut self,value:crate::models::AddSectionQueryPrefs)->Self{self.prefs=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_relative(mut self,value:crate::models::AddSectionQueryRelative)->Self{self.relative=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_import_fromi_tunes(mut self,value:crate::models::AddSectionQueryImportFromiTunes)->Self{self.import_fromi_tunes=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AddSectionSuccess {
    /// HTTP 201 application/json. [`crate::models::AddSectionResponse201`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/responses/201
    Status201(crate::http::ApiResponse<crate::models::AddSectionResponse201,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AddSectionApiError {
    /// HTTP 400 text/html. [`crate::models::AddSectionResponse400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections/post/responses/400
    Status400(crate::http::ApiResponse<crate::models::AddSectionResponse400TextHtml,()>),
}
impl AddSectionSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::AddSectionResponse201,()>{match self{Self::Status201(response)=>response}}
    pub fn into_data(self)->crate::models::AddSectionResponse201{self.into_response().data}
}
impl std::ops::Deref for AddSectionSuccess{type Target=crate::http::ApiResponse<crate::models::AddSectionResponse201,()>;fn deref(&self)->&Self::Target{match self{Self::Status201(response)=>response}}}
impl std::fmt::Display for AddSectionApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","POST /library/sections",response.status),}}}
impl AddSectionApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,}}
}
impl std::error::Error for AddSectionApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum AddSectionError{Api(std::boxed::Box<AddSectionApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for AddSectionError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl AddSectionError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for AddSectionError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for AddSectionError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"addSection",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post" } },method:"POST",path_template:"/library/sections",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/security/0/token/0" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"name",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/10" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"type",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/11" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"scanner",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"agent",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/13" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"metadataAgentProviderGroupId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"language",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/15" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"location",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/16" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Array(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"prefs",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::DeepObject,explode:true,shape:crate::http::Shape::Object {properties:&[],additional:crate::http::AdditionalScalars::AnyScalar},encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"relative",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"importFromiTunes",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/201" },status:crate::http::Status::Exact(201),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/201/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute addSection once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::add_section as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::AddSection)->std::result::Result<operation::AddSectionSuccess,operation::AddSectionError> {
///     client.add_section(input).await
/// }
/// ```
pub async fn add_section<T:crate::http::Transport>(client:&crate::http::Client<T>,input:AddSection)->std::result::Result<AddSectionSuccess,AddSectionError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::AddSectionQueryNameCodec::encode_value(&input.name).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/10" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::AddSectionQueryTypeCodec::encode_value(&input.type_).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/11" },e))?});
    if let std::option::Option::Some(value)=&input.scanner {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::AddSectionQueryScannerCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/12" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::AddSectionQueryAgentCodec::encode_value(&input.agent).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/13" },e))?});
    if let std::option::Option::Some(value)=&input.metadata_agent_provider_group_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::AddSectionQueryMetadataAgentProviderGroupIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/14" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::AddSectionQueryLanguageCodec::encode_value(&input.language).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/15" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::AddSectionQueryLocationCodec::encode_value(&input.location).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/16" },e))?});
    if let std::option::Option::Some(value)=&input.prefs {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::AddSectionQueryPrefsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.relative {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::AddSectionQueryRelativeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.import_fromi_tunes {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::AddSectionQueryImportFromiTunesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/parameters/19" },e))?});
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
            let data=crate::codecs::AddSectionResponse201Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/201" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(AddSectionSuccess::Status201(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::AddSectionResponse400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections/post/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(AddSectionError::Api(std::boxed::Box::new(AddSectionApiError::Status400(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::add_section as operation;\n\npub async fn first_request(api_key: String, parameter_name: plex_api::models::AddSectionQueryName, parameter_type_: plex_api::models::AddSectionQueryType, parameter_agent: plex_api::models::AddSectionQueryAgent, parameter_language: plex_api::models::AddSectionQueryLanguage, parameter_location: plex_api::models::AddSectionQueryLocation)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::AddSection::new(parameter_name, parameter_type_, parameter_agent, parameter_language, parameter_location);\n    let response=client.add_section(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
