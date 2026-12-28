//! Link a PIN to an account (OAuth completion).
//! OpenAPI operation: linkOAuthPin. Source: file:///plex-api-spec.yaml#/paths/~1pins~1link/put

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct LinkOAuthPin {
    /// A source-declared body representation, validated before transport.
    pub body:std::option::Option<LinkOAuthPinBody>,
    content_type:std::option::Option<std::string::String>,
}
impl LinkOAuthPin {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{body:std::option::Option::None,content_type:std::option::Option::None,} }
    #[must_use]
    pub fn with_body(mut self,value:LinkOAuthPinBody)->Self{self.body=std::option::Option::Some(value);self}
    /// Select a concrete declared request representation (required for a wildcard).
    #[must_use]
    pub fn with_content_type(mut self,value:impl Into<std::string::String>)->Self{self.content_type=std::option::Option::Some(value.into());self}
}
impl std::default::Default for LinkOAuthPin{fn default()->Self{Self::new()}}
/// Explicit native request-media choices. A concrete Content-Type selects this variant's source codec.
#[derive(Debug,Clone)]
pub enum LinkOAuthPinBody {
    /// application/json
    ApplicationJson(crate::models::LinkOAuthPinRequest),
    /// application/x-www-form-urlencoded
    ApplicationXWwwFormUrlencoded(LinkOAuthPinBodyApplicationXWwwFormUrlencoded),
}
/// Native finite form aggregate. Structural required/extras/cardinality rules
/// are separate from part codecs; bytes never enter JSON validation.
#[derive(Debug,Clone)]
pub struct LinkOAuthPinBodyApplicationXWwwFormUrlencoded {
    /// Source: file:///plex-api-spec.yaml#/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema/properties/authToken
    pub auth_token:std::option::Option<crate::models::LinkOAuthPinRequestFormAuthToken>,
    /// Source: file:///plex-api-spec.yaml#/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema/properties/pin
    pub pin:std::option::Option<crate::models::LinkOAuthPinRequestFormPin>,
}
impl LinkOAuthPinBodyApplicationXWwwFormUrlencoded {
    #[must_use]
    pub fn new()->Self{Self{auth_token:std::option::Option::None,pin:std::option::Option::None,}}
    #[must_use]
    pub fn with_auth_token(mut self,value:crate::models::LinkOAuthPinRequestFormAuthToken)->Self{self.auth_token=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_pin(mut self,value:crate::models::LinkOAuthPinRequestFormPin)->Self{self.pin=std::option::Option::Some(value);self}
}
impl std::default::Default for LinkOAuthPinBodyApplicationXWwwFormUrlencoded{fn default()->Self{Self::new()}}
/// Structural and part codec wire descriptors.
pub static LINK_O_AUTH_PIN_BODY_APPLICATION_X_WWW_FORM_URLENCODED_SPEC:crate::http::AggregateSpec=crate::http::AggregateSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema" },multipart:false,positional:false,parts:&[crate::http::PartSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema/properties/authToken" },name:Some("authToken"),required:false,repeated:false,min_items:None,max_items:None,media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema/properties/authToken" },declared:"text/plain",range:crate::http::MediaRange::Concrete("text","plain"),parameters:&[],kind:crate::http::MediaKind::Text}],kind:crate::http::PartKind::Text(crate::http::ScalarType::String),max_bytes:33554432},crate::http::PartSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema/properties/pin" },name:Some("pin"),required:false,repeated:false,min_items:None,max_items:None,media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded/schema/properties/pin" },declared:"text/plain",range:crate::http::MediaRange::Concrete("text","plain"),parameters:&[],kind:crate::http::MediaKind::Text}],kind:crate::http::PartKind::Text(crate::http::ScalarType::String),max_bytes:33554432}],additional:std::option::Option::None,required:&[],min:None,max:None};
impl LinkOAuthPinBodyApplicationXWwwFormUrlencoded {
    /// Validate native structure and serialize a finite form/multipart body.
    pub fn encode(&self,content_type:&str,limits:crate::http::Limits)->std::result::Result<(std::vec::Vec<u8>,std::string::String),crate::http::SdkError>{
        let spec=&LINK_O_AUTH_PIN_BODY_APPLICATION_X_WWW_FORM_URLENCODED_SPEC;
        let mut counts=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.auth_token {
        let _=value;
        counts.push(("authToken".into(),1usize));
        }
        if let std::option::Option::Some(value)=&self.pin {
        let _=value;
        counts.push(("pin".into(),1usize));
        }
        crate::http::validate_counts(&OPERATION,spec,&counts)?;
        let mut parts=std::vec::Vec::new();
        let mut total=0usize;
        if let std::option::Option::Some(value)=&self.auth_token {
        let wire=crate::codecs::LinkOAuthPinRequestFormAuthTokenCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[0]).source,e))?;
        let part=crate::http::encode_part(&OPERATION,&spec.parts[0],Some("authToken"),crate::http::PartValue::Json(&wire),std::option::Option::None,std::option::Option::None,std::vec::Vec::new(),false,limits)?;
        total=total.saturating_add(part.bytes.len());
        if total>limits.request{return std::result::Result::Err(crate::http::resource_error(OPERATION.source,(&spec.parts[0]).source,"aggregate part bytes exceed the request ceiling"));}
        parts.push(part);
        }
        if let std::option::Option::Some(value)=&self.pin {
        let wire=crate::codecs::LinkOAuthPinRequestFormPinCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[1]).source,e))?;
        let part=crate::http::encode_part(&OPERATION,&spec.parts[1],Some("pin"),crate::http::PartValue::Json(&wire),std::option::Option::None,std::option::Option::None,std::vec::Vec::new(),false,limits)?;
        total=total.saturating_add(part.bytes.len());
        if total>limits.request{return std::result::Result::Err(crate::http::resource_error(OPERATION.source,(&spec.parts[1]).source,"aggregate part bytes exceed the request ceiling"));}
        parts.push(part);
        }
        let _=total;
        crate::http::prepare_parts(&OPERATION,spec,parts,content_type,limits)
    }
    /// Decode finite parts and validate each source-bound native payload.
    pub fn decode(bytes:&[u8],content_type:&str,limits:crate::http::Limits)->std::result::Result<Self,crate::http::SdkError>{
        let spec=&LINK_O_AUTH_PIN_BODY_APPLICATION_X_WWW_FORM_URLENCODED_SPEC;
        let mut parsed=crate::http::parse_parts(&OPERATION,spec,bytes,content_type,limits)?;
        let mut values=std::mem::take(&mut parsed.fields[0]);
        let auth_token=if values.is_empty(){std::option::Option::None}else{std::option::Option::Some({let part=values.pop().expect("structural required property checked");(||{std::result::Result::Ok::<_,crate::http::SdkError>(crate::codecs::LinkOAuthPinRequestFormAuthTokenCodec::decode_value(crate::http::decode_part_value(&OPERATION,&spec.parts[0],&part,false)?).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[0]).source,e))?)})()?})};
        let mut values=std::mem::take(&mut parsed.fields[1]);
        let pin=if values.is_empty(){std::option::Option::None}else{std::option::Option::Some({let part=values.pop().expect("structural required property checked");(||{std::result::Result::Ok::<_,crate::http::SdkError>(crate::codecs::LinkOAuthPinRequestFormPinCodec::decode_value(crate::http::decode_part_value(&OPERATION,&spec.parts[1],&part,false)?).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[1]).source,e))?)})()?})};
        std::result::Result::Ok(Self{auth_token,pin})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum LinkOAuthPinSuccess {
    /// HTTP 200 application/json. [`crate::models::LinkOAuthPinResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1pins~1link/put/responses/200
    Status200(crate::http::ApiResponse<crate::models::LinkOAuthPinResponse200,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum LinkOAuthPinApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1pins~1link/put/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1pins~1link/put/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl LinkOAuthPinSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::LinkOAuthPinResponse200,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::LinkOAuthPinResponse200{self.into_response().data}
}
impl std::ops::Deref for LinkOAuthPinSuccess{type Target=crate::http::ApiResponse<crate::models::LinkOAuthPinResponse200,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for LinkOAuthPinApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /pins/link",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /pins/link",response.status),}}}
impl LinkOAuthPinApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for LinkOAuthPinApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum LinkOAuthPinError{Api(std::boxed::Box<LinkOAuthPinApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for LinkOAuthPinError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl LinkOAuthPinError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for LinkOAuthPinError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for LinkOAuthPinError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"linkOAuthPin",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put" } },method:"PUT",path_template:"/pins/link",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/servers/0" } }),template:"https://plex.tv/api/v2",name:std::option::Option::None,description:std::option::Option::None,variables:&[]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[],request_media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json},crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1x-www-form-urlencoded" },declared:"application/x-www-form-urlencoded",range:crate::http::MediaRange::Concrete("application","x-www-form-urlencoded"),parameters:&[],kind:crate::http::MediaKind::Form}],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute linkOAuthPin once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::link_o_auth_pin as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::LinkOAuthPin)->std::result::Result<operation::LinkOAuthPinSuccess,operation::LinkOAuthPinError> {
///     client.link_o_auth_pin(input).await
/// }
/// ```
pub async fn link_o_auth_pin<T:crate::http::Transport>(client:&crate::http::Client<T>,input:LinkOAuthPin)->std::result::Result<LinkOAuthPinSuccess,LinkOAuthPinError>{
    let limits=client.limits(&OPERATION)?;
    let parameters=std::vec::Vec::new();
    let body=if let std::option::Option::Some(value)=&input.body {
        let (index,bytes,content_type)=match value {
            LinkOAuthPinBody::ApplicationJson(value)=>{let content_type=input.content_type.as_deref().unwrap_or("application/json").to_owned();let (bytes,content_type)=(crate::http::json_bytes(&OPERATION,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1json" },&crate::codecs::LinkOAuthPinRequestCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/requestBody/content/application~1json" },e))?)?,content_type);(0,bytes,content_type)},
            LinkOAuthPinBody::ApplicationXWwwFormUrlencoded(value)=>{let content_type=input.content_type.as_deref().unwrap_or("application/x-www-form-urlencoded").to_owned();let (bytes,content_type)=(value).encode(&content_type,limits)?;(1,bytes,content_type)},
        };
        std::option::Option::Some(crate::http::PreparedBody::new(&OPERATION,index,content_type,bytes)?)
    }else{std::option::Option::None};
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::LinkOAuthPinResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(LinkOAuthPinSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(LinkOAuthPinError::Api(std::boxed::Box::new(LinkOAuthPinApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1pins~1link/put/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(LinkOAuthPinError::Api(std::boxed::Box::new(LinkOAuthPinApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn link_o_auth_pin_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<LinkOAuthPinSuccess,LinkOAuthPinError>{link_o_auth_pin(client,LinkOAuthPin::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.link_o_auth_pin_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
