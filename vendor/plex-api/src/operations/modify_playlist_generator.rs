//! Modify a playlist generator.  Only used for optimizer
//! OpenAPI operation: modifyPlaylistGenerator. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct ModifyPlaylistGenerator {
    /// The ID of the playlist. Sent in the path as &#96;playlistId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/10
    pub playlist_id:crate::models::ModifyPlaylistGeneratorPathPlaylistId,
    /// The generator item ID to modify. Sent in the path as &#96;generatorId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/11
    pub generator_id:crate::models::ModifyPlaylistGeneratorPathGeneratorId,
    /// The title of the generator. Sent as the query parameter &#96;Item&#91;title&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/12
    pub item_title:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemTitle>,
    /// The type of the generator. Sent as the query parameter &#96;Item&#91;type&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/13
    pub item_type:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemType>,
    /// The target of the generator. Sent as the query parameter &#96;Item&#91;target&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/14
    pub item_target:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemTarget>,
    /// The tag ID of the target. Sent as the query parameter &#96;Item&#91;targetTagID&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/15
    pub item_target_tag_id:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemTargetTagId>,
    /// The ID of the location, or -1 for none. Sent as the query parameter &#96;Item&#91;locationID&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/16
    pub item_location_id:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemLocationId>,
    /// The URI of the content the generator reads. Sent as the query parameter &#96;Item&#91;Location&#93;&#91;uri&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/17
    pub item_location_uri:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemLocationUri>,
    /// Whether the generator keeps all items or a limited number. Sent as the query parameter &#96;Item&#91;Policy&#93;&#91;scope&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/18
    pub item_policy_scope:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemPolicyScope>,
    /// The number of items to keep when the scope is &#96;count&#96;. Sent as the query parameter &#96;Item&#91;Policy&#93;&#91;value&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/19
    pub item_policy_value:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemPolicyValue>,
    /// Whether to include only unwatched items. Sent as the query parameter &#96;Item&#91;Policy&#93;&#91;unwatched&#93;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/20
    pub item_policy_unwatched:std::option::Option<crate::models::ModifyPlaylistGeneratorQueryItemPolicyUnwatched>,
}
impl ModifyPlaylistGenerator {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(playlist_id:crate::models::ModifyPlaylistGeneratorPathPlaylistId,generator_id:crate::models::ModifyPlaylistGeneratorPathGeneratorId)->Self { Self{playlist_id:playlist_id,generator_id:generator_id,item_title:std::option::Option::None,item_type:std::option::Option::None,item_target:std::option::Option::None,item_target_tag_id:std::option::Option::None,item_location_id:std::option::Option::None,item_location_uri:std::option::Option::None,item_policy_scope:std::option::Option::None,item_policy_value:std::option::Option::None,item_policy_unwatched:std::option::Option::None,} }
    #[must_use]
    pub fn with_item_title(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemTitle)->Self{self.item_title=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_type(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemType)->Self{self.item_type=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_target(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemTarget)->Self{self.item_target=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_target_tag_id(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemTargetTagId)->Self{self.item_target_tag_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_location_id(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemLocationId)->Self{self.item_location_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_location_uri(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemLocationUri)->Self{self.item_location_uri=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_policy_scope(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemPolicyScope)->Self{self.item_policy_scope=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_policy_value(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemPolicyValue)->Self{self.item_policy_value=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_item_policy_unwatched(mut self,value:crate::models::ModifyPlaylistGeneratorQueryItemPolicyUnwatched)->Self{self.item_policy_unwatched=std::option::Option::Some(value);self}
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ModifyPlaylistGeneratorSuccess {
    /// HTTP 200 application/json. [`crate::models::SlashPostResponses200Response`]. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/200
    Status200(crate::http::ApiResponse<crate::models::SlashPostResponses200Response,()>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ModifyPlaylistGeneratorApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::ModifyPlaylistGeneratorResponse404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404
    Status404(crate::http::ApiResponse<crate::models::ModifyPlaylistGeneratorResponse404TextHtml,()>),
}
impl ModifyPlaylistGeneratorSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::SlashPostResponses200Response,()>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::SlashPostResponses200Response{self.into_response().data}
}
impl std::ops::Deref for ModifyPlaylistGeneratorSuccess{type Target=crate::http::ApiResponse<crate::models::SlashPostResponses200Response,()>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for ModifyPlaylistGeneratorApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /playlists/{playlistId}/items/{generatorId}",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","PUT /playlists/{playlistId}/items/{generatorId}",response.status),}}}
impl ModifyPlaylistGeneratorApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for ModifyPlaylistGeneratorApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum ModifyPlaylistGeneratorError{Api(std::boxed::Box<ModifyPlaylistGeneratorApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for ModifyPlaylistGeneratorError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl ModifyPlaylistGeneratorError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for ModifyPlaylistGeneratorError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for ModifyPlaylistGeneratorError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"modifyPlaylistGenerator",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put" } },method:"PUT",path_template:"/playlists/{playlistId}/items/{generatorId}",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"playlistId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"generatorId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/11" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[title]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[type]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[target]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[targetTagID]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[locationID]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[Location][uri]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[Policy][scope]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[Policy][value]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"Item[Policy][unwatched]",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/slash-post-responses-200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute modifyPlaylistGenerator once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::modify_playlist_generator as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::ModifyPlaylistGenerator)->std::result::Result<operation::ModifyPlaylistGeneratorSuccess,operation::ModifyPlaylistGeneratorError> {
///     client.modify_playlist_generator(input).await
/// }
/// ```
pub async fn modify_playlist_generator<T:crate::http::Transport>(client:&crate::http::Client<T>,input:ModifyPlaylistGenerator)->std::result::Result<ModifyPlaylistGeneratorSuccess,ModifyPlaylistGeneratorError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::ModifyPlaylistGeneratorPathPlaylistIdCodec::encode_value(&input.playlist_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/10" },e))?});
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::ModifyPlaylistGeneratorPathGeneratorIdCodec::encode_value(&input.generator_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/11" },e))?});
    if let std::option::Option::Some(value)=&input.item_title {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::ModifyPlaylistGeneratorQueryItemTitleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_type {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::ModifyPlaylistGeneratorQueryItemTypeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_target {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::ModifyPlaylistGeneratorQueryItemTargetCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_target_tag_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::ModifyPlaylistGeneratorQueryItemTargetTagIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_location_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::ModifyPlaylistGeneratorQueryItemLocationIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_location_uri {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::ModifyPlaylistGeneratorQueryItemLocationUriCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_policy_scope {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::ModifyPlaylistGeneratorQueryItemPolicyScopeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_policy_value {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::ModifyPlaylistGeneratorQueryItemPolicyValueCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.item_policy_unwatched {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::ModifyPlaylistGeneratorQueryItemPolicyUnwatchedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/parameters/20" },e))?});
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
            let data=crate::codecs::SlashPostResponses200ResponseCodec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(ModifyPlaylistGeneratorSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(ModifyPlaylistGeneratorError::Api(std::boxed::Box::new(ModifyPlaylistGeneratorApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::ModifyPlaylistGeneratorResponse404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1playlists~1{playlistId}~1items~1{generatorId}/put/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(ModifyPlaylistGeneratorError::Api(std::boxed::Box::new(ModifyPlaylistGeneratorApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::modify_playlist_generator as operation;\n\npub async fn first_request(api_key: String, parameter_playlist_id: plex_api::models::ModifyPlaylistGeneratorPathPlaylistId, parameter_generator_id: plex_api::models::ModifyPlaylistGeneratorPathGeneratorId)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::ModifyPlaylistGenerator::new(parameter_playlist_id, parameter_generator_id);\n    let response=client.modify_playlist_generator(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
