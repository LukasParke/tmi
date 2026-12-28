//! Search movies and shows in Plex Discover.
//! OpenAPI operation: searchDiscover. Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct SearchDiscover {
    /// The search query string. Sent as the query parameter &#96;query&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/parameters/10
    pub query:std::option::Option<crate::models::SearchDiscoverQueryQuery>,
    /// Maximum number of items to return. Sent as the query parameter &#96;limit&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/parameters/11
    pub limit:std::option::Option<crate::models::SearchDiscoverQueryLimit>,
    /// Types of content to search for. Sent as the query parameter &#96;searchTypes&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/parameters/12
    pub search_types:std::option::Option<crate::models::SearchDiscoverQuerySearchTypes>,
    /// Providers to include in the search. Sent as the query parameter &#96;searchProviders&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/parameters/13
    pub search_providers:std::option::Option<crate::models::SearchDiscoverQuerySearchProviders>,
    /// Include metadata in the search results. Sent as the query parameter &#96;includeMetadata&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/parameters/14
    pub include_metadata:std::option::Option<crate::models::SearchDiscoverQueryIncludeMetadata>,
}
impl SearchDiscover {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{query:std::option::Option::None,limit:std::option::Option::None,search_types:std::option::Option::None,search_providers:std::option::Option::None,include_metadata:std::option::Option::None,} }
    #[must_use]
    pub fn with_query(mut self,value:crate::models::SearchDiscoverQueryQuery)->Self{self.query=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_limit(mut self,value:crate::models::SearchDiscoverQueryLimit)->Self{self.limit=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_search_types(mut self,value:crate::models::SearchDiscoverQuerySearchTypes)->Self{self.search_types=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_search_providers(mut self,value:crate::models::SearchDiscoverQuerySearchProviders)->Self{self.search_providers=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_metadata(mut self,value:crate::models::SearchDiscoverQueryIncludeMetadata)->Self{self.include_metadata=std::option::Option::Some(value);self}
}
impl std::default::Default for SearchDiscover{fn default()->Self{Self::new()}}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum SearchDiscoverSuccess {
    /// HTTP 200 application/json. [`crate::models::SearchDiscoverResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::SearchDiscoverResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum SearchDiscoverApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1search/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl SearchDiscoverSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::SearchDiscoverResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::SearchDiscoverResponse200{self.into_response().data}
}
impl std::ops::Deref for SearchDiscoverSuccess{type Target=crate::http::ApiResponse<crate::models::SearchDiscoverResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for SearchDiscoverApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/search",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/search",response.status),}}}
impl SearchDiscoverApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for SearchDiscoverApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum SearchDiscoverError{Api(std::boxed::Box<SearchDiscoverApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for SearchDiscoverError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl SearchDiscoverError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for SearchDiscoverError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for SearchDiscoverError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"searchDiscover",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get" } },method:"GET",path_template:"/library/search",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/servers/0" } }),template:"https://discover.provider.plex.tv",name:std::option::Option::None,description:std::option::Option::None,variables:&[]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"query",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"limit",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"searchTypes",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"searchProviders",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeMetadata",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute searchDiscover once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::search_discover as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::SearchDiscover)->std::result::Result<operation::SearchDiscoverSuccess,operation::SearchDiscoverError> {
///     client.search_discover(input).await
/// }
/// ```
pub async fn search_discover<T:crate::http::Transport>(client:&crate::http::Client<T>,input:SearchDiscover)->std::result::Result<SearchDiscoverSuccess,SearchDiscoverError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.query {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::SearchDiscoverQueryQueryCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.limit {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::SearchDiscoverQueryLimitCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.search_types {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::SearchDiscoverQuerySearchTypesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.search_providers {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::SearchDiscoverQuerySearchProvidersCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_metadata {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::SearchDiscoverQueryIncludeMetadataCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/parameters/14" },e))?});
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
            let data=crate::codecs::SearchDiscoverResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(SearchDiscoverSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(SearchDiscoverError::Api(std::boxed::Box::new(SearchDiscoverApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1search/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(SearchDiscoverError::Api(std::boxed::Box::new(SearchDiscoverApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn search_discover_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<SearchDiscoverSuccess,SearchDiscoverError>{search_discover(client,SearchDiscover::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.search_discover_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
