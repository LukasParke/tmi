//! Sign in user with username and password and return user data with Plex authentication token
//! OpenAPI operation: postUsersSignInData. Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct PostUsersSignInData {
    /// A source-declared body representation, validated before transport.
    pub body:std::option::Option<PostUsersSignInDataBodyApplicationXWwwFormUrlencoded>,
    content_type:std::option::Option<std::string::String>,
}
impl PostUsersSignInData {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{body:std::option::Option::None,content_type:std::option::Option::None,} }
    #[must_use]
    pub fn with_body(mut self,value:PostUsersSignInDataBodyApplicationXWwwFormUrlencoded)->Self{self.body=std::option::Option::Some(value);self}
    /// Select a concrete declared request representation (required for a wildcard).
    #[must_use]
    pub fn with_content_type(mut self,value:impl Into<std::string::String>)->Self{self.content_type=std::option::Option::Some(value.into());self}
}
impl std::default::Default for PostUsersSignInData{fn default()->Self{Self::new()}}
/// Native finite form aggregate. Structural required/extras/cardinality rules
/// are separate from part codecs; bytes never enter JSON validation.
#[derive(Debug,Clone)]
pub struct PostUsersSignInDataBodyApplicationXWwwFormUrlencoded {
    /// Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/login
    pub login:crate::models::PostUsersSignInDataRequestFormLogin,
    /// Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/password
    pub password:crate::models::PostUsersSignInDataRequestFormPassword,
    /// Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/rememberMe
    pub remember_me:std::option::Option<crate::models::PostUsersSignInDataRequestFormRememberMe>,
    /// Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/verificationCode
    pub verification_code:std::option::Option<crate::models::PostUsersSignInDataRequestFormVerificationCode>,
}
impl PostUsersSignInDataBodyApplicationXWwwFormUrlencoded {
    #[must_use]
    pub fn new(login:crate::models::PostUsersSignInDataRequestFormLogin,password:crate::models::PostUsersSignInDataRequestFormPassword)->Self{Self{login:login,password:password,remember_me:std::option::Option::None,verification_code:std::option::Option::None,}}
    #[must_use]
    pub fn with_remember_me(mut self,value:crate::models::PostUsersSignInDataRequestFormRememberMe)->Self{self.remember_me=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_verification_code(mut self,value:crate::models::PostUsersSignInDataRequestFormVerificationCode)->Self{self.verification_code=std::option::Option::Some(value);self}
}
/// Structural and part codec wire descriptors.
pub static POST_USERS_SIGN_IN_DATA_BODY_APPLICATION_X_WWW_FORM_URLENCODED_SPEC:crate::http::AggregateSpec=crate::http::AggregateSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema" },multipart:false,positional:false,parts:&[crate::http::PartSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/login" },name:Some("login"),required:true,repeated:false,min_items:None,max_items:None,media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/login" },declared:"text/plain",range:crate::http::MediaRange::Concrete("text","plain"),parameters:&[],kind:crate::http::MediaKind::Text}],kind:crate::http::PartKind::Text(crate::http::ScalarType::String),max_bytes:33554432},crate::http::PartSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/password" },name:Some("password"),required:true,repeated:false,min_items:None,max_items:None,media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/password" },declared:"text/plain",range:crate::http::MediaRange::Concrete("text","plain"),parameters:&[],kind:crate::http::MediaKind::Text}],kind:crate::http::PartKind::Text(crate::http::ScalarType::String),max_bytes:33554432},crate::http::PartSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/rememberMe" },name:Some("rememberMe"),required:false,repeated:false,min_items:None,max_items:None,media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/rememberMe" },declared:"text/plain",range:crate::http::MediaRange::Concrete("text","plain"),parameters:&[],kind:crate::http::MediaKind::Text}],kind:crate::http::PartKind::Text(crate::http::ScalarType::Boolean),max_bytes:33554432},crate::http::PartSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/verificationCode" },name:Some("verificationCode"),required:false,repeated:false,min_items:None,max_items:None,media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded/schema/properties/verificationCode" },declared:"text/plain",range:crate::http::MediaRange::Concrete("text","plain"),parameters:&[],kind:crate::http::MediaKind::Text}],kind:crate::http::PartKind::Text(crate::http::ScalarType::String),max_bytes:33554432}],additional:std::option::Option::None,required:&["login", "password"],min:None,max:None};
impl PostUsersSignInDataBodyApplicationXWwwFormUrlencoded {
    /// Validate native structure and serialize a finite form/multipart body.
    pub fn encode(&self,content_type:&str,limits:crate::http::Limits)->std::result::Result<(std::vec::Vec<u8>,std::string::String),crate::http::SdkError>{
        let spec=&POST_USERS_SIGN_IN_DATA_BODY_APPLICATION_X_WWW_FORM_URLENCODED_SPEC;
        let mut counts=std::vec::Vec::new();
        counts.push(("login".into(),1usize));
        counts.push(("password".into(),1usize));
        if let std::option::Option::Some(value)=&self.remember_me {
        let _=value;
        counts.push(("rememberMe".into(),1usize));
        }
        if let std::option::Option::Some(value)=&self.verification_code {
        let _=value;
        counts.push(("verificationCode".into(),1usize));
        }
        crate::http::validate_counts(&OPERATION,spec,&counts)?;
        let mut parts=std::vec::Vec::new();
        let mut total=0usize;
        let wire=crate::codecs::PostUsersSignInDataRequestFormLoginCodec::encode_value(&self.login).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[0]).source,e))?;
        let part=crate::http::encode_part(&OPERATION,&spec.parts[0],Some("login"),crate::http::PartValue::Json(&wire),std::option::Option::None,std::option::Option::None,std::vec::Vec::new(),false,limits)?;
        total=total.saturating_add(part.bytes.len());
        if total>limits.request{return std::result::Result::Err(crate::http::resource_error(OPERATION.source,(&spec.parts[0]).source,"aggregate part bytes exceed the request ceiling"));}
        parts.push(part);
        let wire=crate::codecs::PostUsersSignInDataRequestFormPasswordCodec::encode_value(&self.password).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[1]).source,e))?;
        let part=crate::http::encode_part(&OPERATION,&spec.parts[1],Some("password"),crate::http::PartValue::Json(&wire),std::option::Option::None,std::option::Option::None,std::vec::Vec::new(),false,limits)?;
        total=total.saturating_add(part.bytes.len());
        if total>limits.request{return std::result::Result::Err(crate::http::resource_error(OPERATION.source,(&spec.parts[1]).source,"aggregate part bytes exceed the request ceiling"));}
        parts.push(part);
        if let std::option::Option::Some(value)=&self.remember_me {
        let wire=crate::codecs::PostUsersSignInDataRequestFormRememberMeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[2]).source,e))?;
        let part=crate::http::encode_part(&OPERATION,&spec.parts[2],Some("rememberMe"),crate::http::PartValue::Json(&wire),std::option::Option::None,std::option::Option::None,std::vec::Vec::new(),false,limits)?;
        total=total.saturating_add(part.bytes.len());
        if total>limits.request{return std::result::Result::Err(crate::http::resource_error(OPERATION.source,(&spec.parts[2]).source,"aggregate part bytes exceed the request ceiling"));}
        parts.push(part);
        }
        if let std::option::Option::Some(value)=&self.verification_code {
        let wire=crate::codecs::PostUsersSignInDataRequestFormVerificationCodeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[3]).source,e))?;
        let part=crate::http::encode_part(&OPERATION,&spec.parts[3],Some("verificationCode"),crate::http::PartValue::Json(&wire),std::option::Option::None,std::option::Option::None,std::vec::Vec::new(),false,limits)?;
        total=total.saturating_add(part.bytes.len());
        if total>limits.request{return std::result::Result::Err(crate::http::resource_error(OPERATION.source,(&spec.parts[3]).source,"aggregate part bytes exceed the request ceiling"));}
        parts.push(part);
        }
        let _=total;
        crate::http::prepare_parts(&OPERATION,spec,parts,content_type,limits)
    }
    /// Decode finite parts and validate each source-bound native payload.
    pub fn decode(bytes:&[u8],content_type:&str,limits:crate::http::Limits)->std::result::Result<Self,crate::http::SdkError>{
        let spec=&POST_USERS_SIGN_IN_DATA_BODY_APPLICATION_X_WWW_FORM_URLENCODED_SPEC;
        let mut parsed=crate::http::parse_parts(&OPERATION,spec,bytes,content_type,limits)?;
        let mut values=std::mem::take(&mut parsed.fields[0]);
        let login={let part=values.pop().expect("structural required property checked");(||{std::result::Result::Ok::<_,crate::http::SdkError>(crate::codecs::PostUsersSignInDataRequestFormLoginCodec::decode_value(crate::http::decode_part_value(&OPERATION,&spec.parts[0],&part,false)?).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[0]).source,e))?)})()?};
        let mut values=std::mem::take(&mut parsed.fields[1]);
        let password={let part=values.pop().expect("structural required property checked");(||{std::result::Result::Ok::<_,crate::http::SdkError>(crate::codecs::PostUsersSignInDataRequestFormPasswordCodec::decode_value(crate::http::decode_part_value(&OPERATION,&spec.parts[1],&part,false)?).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[1]).source,e))?)})()?};
        let mut values=std::mem::take(&mut parsed.fields[2]);
        let remember_me=if values.is_empty(){std::option::Option::None}else{std::option::Option::Some({let part=values.pop().expect("structural required property checked");(||{std::result::Result::Ok::<_,crate::http::SdkError>(crate::codecs::PostUsersSignInDataRequestFormRememberMeCodec::decode_value(crate::http::decode_part_value(&OPERATION,&spec.parts[2],&part,false)?).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[2]).source,e))?)})()?})};
        let mut values=std::mem::take(&mut parsed.fields[3]);
        let verification_code=if values.is_empty(){std::option::Option::None}else{std::option::Option::Some({let part=values.pop().expect("structural required property checked");(||{std::result::Result::Ok::<_,crate::http::SdkError>(crate::codecs::PostUsersSignInDataRequestFormVerificationCodeCodec::decode_value(crate::http::decode_part_value(&OPERATION,&spec.parts[3],&part,false)?).map_err(|e|crate::http::request_codec_error(OPERATION.source,(&spec.parts[3]).source,e))?)})()?})};
        std::result::Result::Ok(Self{login,password,remember_me,verification_code})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum PostUsersSignInDataSuccess {
    /// HTTP 201 application/json. [`crate::models::PostUsersSignInDataResponse201`]. Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/responses/201
    Status201(crate::http::ApiResponse<crate::models::PostUsersSignInDataResponse201,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum PostUsersSignInDataApiError {
    /// HTTP 400 application/json. [`crate::models::PostUsersSignInDataResponse400`]. Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/responses/400
    Status400(crate::http::ApiResponse<crate::models::PostUsersSignInDataResponse400,()>),
    /// HTTP 401 application/json. [`crate::models::PostUsersSignInDataResponse401`]. Source: file:///plex-api-spec.yaml#/paths/~1users~1signin/post/responses/401
    Status401(crate::http::ApiResponse<crate::models::PostUsersSignInDataResponse401,()>),
}
impl PostUsersSignInDataSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::PostUsersSignInDataResponse201,()>{match self{Self::Status201(response)=>response}}
    pub fn into_data(self)->crate::models::PostUsersSignInDataResponse201{self.into_response().data}
}
impl std::ops::Deref for PostUsersSignInDataSuccess{type Target=crate::http::ApiResponse<crate::models::PostUsersSignInDataResponse201,()>;fn deref(&self)->&Self::Target{match self{Self::Status201(response)=>response}}}
impl std::fmt::Display for PostUsersSignInDataApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","POST /users/signin",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","POST /users/signin",response.status),}}}
impl PostUsersSignInDataApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for PostUsersSignInDataApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum PostUsersSignInDataError{Api(std::boxed::Box<PostUsersSignInDataApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for PostUsersSignInDataError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl PostUsersSignInDataError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for PostUsersSignInDataError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for PostUsersSignInDataError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"postUsersSignInData",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post" } },method:"POST",path_template:"/users/signin",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/servers/0" } }),template:"https://plex.tv/api/v2",name:std::option::Option::None,description:std::option::Option::None,variables:&[]}],security:crate::http::Security::NoAuth(crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/security" }),parameters:&[],request_media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/requestBody/content/application~1x-www-form-urlencoded" },declared:"application/x-www-form-urlencoded",range:crate::http::MediaRange::Concrete("application","x-www-form-urlencoded"),parameters:&[],kind:crate::http::MediaKind::Form}],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/201" },status:crate::http::Status::Exact(201),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/201/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/400/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/401/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]}],accept:"application/json",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute postUsersSignInData once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::post_users_sign_in_data as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::PostUsersSignInData)->std::result::Result<operation::PostUsersSignInDataSuccess,operation::PostUsersSignInDataError> {
///     client.post_users_sign_in_data(input).await
/// }
/// ```
pub async fn post_users_sign_in_data<T:crate::http::Transport>(client:&crate::http::Client<T>,input:PostUsersSignInData)->std::result::Result<PostUsersSignInDataSuccess,PostUsersSignInDataError>{
    let limits=client.limits(&OPERATION)?;
    let parameters=std::vec::Vec::new();
    let body=if let std::option::Option::Some(value)=&input.body {
        let index=0;let content_type=input.content_type.as_deref().unwrap_or("application/x-www-form-urlencoded").to_owned();
        let (bytes,content_type)=(value).encode(&content_type,limits)?;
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
            let data=crate::codecs::PostUsersSignInDataResponse201Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/201" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(PostUsersSignInDataSuccess::Status201(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::PostUsersSignInDataResponse400Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/400" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(PostUsersSignInDataError::Api(std::boxed::Box::new(PostUsersSignInDataApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::PostUsersSignInDataResponse401Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1users~1signin/post/responses/401" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(PostUsersSignInDataError::Api(std::boxed::Box::new(PostUsersSignInDataApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn post_users_sign_in_data_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<PostUsersSignInDataSuccess,PostUsersSignInDataError>{post_users_sign_in_data(client,PostUsersSignInData::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request()->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::new())?;\n    let response=client.post_users_sign_in_data_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
