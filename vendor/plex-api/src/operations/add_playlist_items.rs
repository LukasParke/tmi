//! Adds a generator to a playlist, same parameters as the POST above. With a dumb playlist, this adds the specified items to the playlist. With a smart playlist, passing a new &#96;uri&#96; parameter replaces the rules for the playlist. Returns the playlist.
//! OpenAPI operation: addPlaylistItems. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct AddPlaylistItems {
    /// The ID of the playlist. Sent in the path as &#96;playlistId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put/parameters/10
    pub playlist_id:crate::models::AddPlaylistItemsPathPlaylistId,
    /// The content URI for the playlist. Sent as the query parameter &#96;uri&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put/parameters/11
    pub uri:std::option::Option<crate::models::AddPlaylistItemsQueryUri>,
    /// The play queue to add to a playlist. Sent as the query parameter &#96;playQueueID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put/parameters/12
    pub play_queue_id:std::option::Option<crate::models::AddPlaylistItemsQueryPlayQueueId>,
}
impl AddPlaylistItems {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(playlist_id:crate::models::AddPlaylistItemsPathPlaylistId)->Self { Self{playlist_id:playlist_id,uri:std::option::Option::None,play_queue_id:std::option::Option::None,} }
    #[must_use]
    pub fn with_uri(mut self,value:crate::models::AddPlaylistItemsQueryUri)->Self{self.uri=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_play_queue_id(mut self,value:crate::models::AddPlaylistItemsQueryPlayQueueId)->Self{self.play_queue_id=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AddPlaylistItemsSuccess {
    /// HTTP 200 application/json. [`crate::models::SlashPostResponses200Response`]. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put/responses/200
    Status200(crate::http::ApiResponse<crate::models::SlashPostResponses200Response,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum AddPlaylistItemsApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::AddPlaylistItemsResponse404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items/put/responses/404
    Status404(crate::http::ApiResponse<crate::models::AddPlaylistItemsResponse404TextHtml,()>),
}
impl AddPlaylistItemsSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::SlashPostResponses200Response,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::SlashPostResponses200Response{self.into_response().data}
}
impl std::ops::Deref for AddPlaylistItemsSuccess{type Target=crate::http::ApiResponse<crate::models::SlashPostResponses200Response,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for AddPlaylistItemsApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /playlists/{playlistId}/items",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /playlists/{playlistId}/items",response.status),}}}
impl AddPlaylistItemsApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for AddPlaylistItemsApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum AddPlaylistItemsError{Api(std::boxed::Box<AddPlaylistItemsApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for AddPlaylistItemsError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl AddPlaylistItemsError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for AddPlaylistItemsError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for AddPlaylistItemsError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"addPlaylistItems",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put" } },method:"PUT",path_template:"/playlists/{playlistId}/items",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"playlistId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"uri",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"playQueueID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/slash-post-responses-200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:None};
/// Execute addPlaylistItems once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::add_playlist_items as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::AddPlaylistItems)->std::result::Result<operation::AddPlaylistItemsSuccess,operation::AddPlaylistItemsError> {
///     client.add_playlist_items(input).await
/// }
/// ```
pub async fn add_playlist_items<T:crate::http::Transport>(client:&crate::http::Client<T>,input:AddPlaylistItems)->std::result::Result<AddPlaylistItemsSuccess,AddPlaylistItemsError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::AddPlaylistItemsPathPlaylistIdCodec::encode_value(&input.playlist_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/parameters/10" },e))?});
    if let std::option::Option::Some(value)=&input.uri {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::AddPlaylistItemsQueryUriCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.play_queue_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::AddPlaylistItemsQueryPlayQueueIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/parameters/12" },e))?});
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
            let data=crate::codecs::SlashPostResponses200ResponseCodec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(AddPlaylistItemsSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(AddPlaylistItemsError::Api(std::boxed::Box::new(AddPlaylistItemsApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::AddPlaylistItemsResponse404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items/put/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(AddPlaylistItemsError::Api(std::boxed::Box::new(AddPlaylistItemsApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::add_playlist_items as operation;\n\npub async fn first_request(api_key: String, parameter_playlist_id: plex_api::models::AddPlaylistItemsPathPlaylistId)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::AddPlaylistItems::new(parameter_playlist_id);\n    let response=client.add_playlist_items(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
