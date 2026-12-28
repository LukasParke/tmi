//! The matches endpoint is used to match content external to the library with content inside the library. This is done by passing a series of semantic "hints" about the content (its type, name, or release year). Each type (e.g. movie) has a canonical set of minimal required hints. This ability to match content is useful in a variety of scenarios. For example, in the DVR, the EPG uses the endpoint to match recording rules against airing content. And in the cloud, the UMP uses the endpoint to match up a piece of media with rich metadata. The endpoint response can including multiple matches, if there is ambiguity, each one containing a &#96;score&#96; from 0 to 100. For somewhat historical reasons, anything over 85 is considered a positive match (we prefer false negatives over false positives in general for matching). The &#96;guid&#96; hint is somewhat special, in that it generally represents a unique identity for a piece of media (e.g. the IMDB &#96;ttXXX&#96;) identifier, in contrast with other hints which can be much more ambiguous (e.g. a title of &#96;Jane Eyre&#96;, which could refer to the 1943 or the 2011 version). Episodes require either a season/episode pair, or an air date (or both). Either the path must be sent, or the show title
//! OpenAPI operation: getLibraryMatches. Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetLibraryMatches {
    /// The title to filter by or assign. Sent as the query parameter &#96;title&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/10
    pub title:std::option::Option<crate::models::TitleParameter>,
    /// Type of item to match, such as &#96;1&#96; for a movie. Sent as the query parameter &#96;type&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/11
    pub type_:crate::models::GetLibraryMatchesQueryType,
    /// Include full metadata in the response. Sent as the query parameter &#96;includeFullMetadata&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/12
    pub include_full_metadata:std::option::Option<crate::models::GetLibraryMatchesQueryIncludeFullMetadata>,
    /// Include ancestor metadata in the response. Sent as the query parameter &#96;includeAncestorMetadata&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/13
    pub include_ancestor_metadata:std::option::Option<crate::models::GetLibraryMatchesQueryIncludeAncestorMetadata>,
    /// Include alternate metadata sources in the response. Sent as the query parameter &#96;includeAlternateMetadataSources&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/14
    pub include_alternate_metadata_sources:std::option::Option<crate::models::GetLibraryMatchesQueryIncludeAlternateMetadataSources>,
    /// Used for movies, shows, artists, albums, and tracks. Allowed for various URI schemes, to be defined. Sent as the query parameter &#96;guid&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/15
    pub guid:std::option::Option<crate::models::GetLibraryMatchesQueryGuid>,
    /// Used for movies shows, and albums. Optional. Sent as the query parameter &#96;year&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/16
    pub year:std::option::Option<crate::models::GetLibraryMatchesQueryYear>,
    /// Used for movies, episodes, and tracks. The full path to the media file, used for "cloud-scanning" an item. Sent as the query parameter &#96;path&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/17
    pub path:std::option::Option<crate::models::GetLibraryMatchesQueryPath>,
    /// Used for episodes and tracks. The title of the show/artist. Required if &#96;path&#96; isn't passed. Sent as the query parameter &#96;grandparentTitle&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/18
    pub grandparent_title:std::option::Option<crate::models::GetLibraryMatchesQueryGrandparentTitle>,
    /// Used for episodes. The year of the show. Sent as the query parameter &#96;grandparentYear&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/19
    pub grandparent_year:std::option::Option<crate::models::GetLibraryMatchesQueryGrandparentYear>,
    /// Used for episodes and tracks. The season/album number. Sent as the query parameter &#96;parentIndex&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/20
    pub parent_index:std::option::Option<crate::models::GetLibraryMatchesQueryParentIndex>,
    /// Used for episodes and tracks. The episode/tracks number in the season/album. Sent as the query parameter &#96;index&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/21
    pub index:std::option::Option<crate::models::GetLibraryMatchesQueryIndex>,
    /// Used for episodes. In the format &#96;YYYY-MM-DD&#96;. Sent as the query parameter &#96;originallyAvailableAt&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/22
    pub originally_available_at:std::option::Option<crate::models::GetLibraryMatchesQueryOriginallyAvailableAt>,
    /// Used for albums and tracks. The artist name for albums or the album name for tracks. Sent as the query parameter &#96;parentTitle&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/parameters/23
    pub parent_title:std::option::Option<crate::models::GetLibraryMatchesQueryParentTitle>,
}
impl GetLibraryMatches {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(type_:crate::models::GetLibraryMatchesQueryType)->Self { Self{title:std::option::Option::None,type_:type_,include_full_metadata:std::option::Option::None,include_ancestor_metadata:std::option::Option::None,include_alternate_metadata_sources:std::option::Option::None,guid:std::option::Option::None,year:std::option::Option::None,path:std::option::Option::None,grandparent_title:std::option::Option::None,grandparent_year:std::option::Option::None,parent_index:std::option::Option::None,index:std::option::Option::None,originally_available_at:std::option::Option::None,parent_title:std::option::Option::None,} }
    #[must_use]
    pub fn with_title(mut self,value:crate::models::TitleParameter)->Self{self.title=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_full_metadata(mut self,value:crate::models::GetLibraryMatchesQueryIncludeFullMetadata)->Self{self.include_full_metadata=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_ancestor_metadata(mut self,value:crate::models::GetLibraryMatchesQueryIncludeAncestorMetadata)->Self{self.include_ancestor_metadata=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_alternate_metadata_sources(mut self,value:crate::models::GetLibraryMatchesQueryIncludeAlternateMetadataSources)->Self{self.include_alternate_metadata_sources=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_guid(mut self,value:crate::models::GetLibraryMatchesQueryGuid)->Self{self.guid=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_year(mut self,value:crate::models::GetLibraryMatchesQueryYear)->Self{self.year=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_path(mut self,value:crate::models::GetLibraryMatchesQueryPath)->Self{self.path=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_grandparent_title(mut self,value:crate::models::GetLibraryMatchesQueryGrandparentTitle)->Self{self.grandparent_title=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_grandparent_year(mut self,value:crate::models::GetLibraryMatchesQueryGrandparentYear)->Self{self.grandparent_year=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_parent_index(mut self,value:crate::models::GetLibraryMatchesQueryParentIndex)->Self{self.parent_index=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_index(mut self,value:crate::models::GetLibraryMatchesQueryIndex)->Self{self.index=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_originally_available_at(mut self,value:crate::models::GetLibraryMatchesQueryOriginallyAvailableAt)->Self{self.originally_available_at=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_parent_title(mut self,value:crate::models::GetLibraryMatchesQueryParentTitle)->Self{self.parent_title=std::option::Option::Some(value);self}
}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct GetLibraryMatchesStatus200Headers {
    /// Wire header X-Plex-Container-Start. Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Start
    pub x_plex_container_start:std::option::Option<crate::models::GetLibraryMatchesResponse200HeaderXPlexContainerStart>,
    /// Wire header X-Plex-Container-Total-Size. Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Total-Size
    pub x_plex_container_total_size:std::option::Option<crate::models::GetLibraryMatchesResponse200HeaderXPlexContainerTotalSize>,
}
impl GetLibraryMatchesStatus200Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_total_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::GetLibraryMatchesResponse200HeaderXPlexContainerStart)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_total_size(mut self,value:crate::models::GetLibraryMatchesResponse200HeaderXPlexContainerTotalSize)->Self{self.x_plex_container_total_size=std::option::Option::Some(value);self}
}
impl std::default::Default for GetLibraryMatchesStatus200Headers{fn default()->Self{Self::new()}}
impl GetLibraryMatchesStatus200Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.x_plex_container_start {
        let value=crate::codecs::GetLibraryMatchesResponse200HeaderXPlexContainerStartCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Start".into(),text.into_bytes()));
        }
        if let std::option::Option::Some(value)=&self.x_plex_container_total_size {
        let value=crate::codecs::GetLibraryMatchesResponse200HeaderXPlexContainerTotalSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Total-Size".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let x_plex_container_start=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetLibraryMatchesResponse200HeaderXPlexContainerStartCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let x_plex_container_total_size=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetLibraryMatchesResponse200HeaderXPlexContainerTotalSizeCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        std::result::Result::Ok(Self{x_plex_container_start,x_plex_container_total_size})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetLibraryMatchesSuccess {
    /// HTTP 200 application/json. [`crate::models::GetLibraryMatchesResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::GetLibraryMatchesResponse200,GetLibraryMatchesStatus200Headers>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetLibraryMatchesApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1matches/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl GetLibraryMatchesSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::GetLibraryMatchesResponse200,GetLibraryMatchesStatus200Headers>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::GetLibraryMatchesResponse200{self.into_response().data}
}
impl std::ops::Deref for GetLibraryMatchesSuccess{type Target=crate::http::ApiResponse<crate::models::GetLibraryMatchesResponse200,GetLibraryMatchesStatus200Headers>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetLibraryMatchesApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/matches",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/matches",response.status),}}}
impl GetLibraryMatchesApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for GetLibraryMatchesApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetLibraryMatchesError{Api(std::boxed::Box<GetLibraryMatchesApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetLibraryMatchesError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetLibraryMatchesError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetLibraryMatchesError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetLibraryMatchesError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getLibraryMatches",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get" } },method:"GET",path_template:"/library/matches",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"title",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"type",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeFullMetadata",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeAncestorMetadata",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeAlternateMetadataSources",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"guid",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"year",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"path",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"grandparentTitle",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"grandparentYear",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"parentIndex",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"index",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"originallyAvailableAt",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"parentTitle",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getLibraryMatches once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_library_matches as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetLibraryMatches)->std::result::Result<operation::GetLibraryMatchesSuccess,operation::GetLibraryMatchesError> {
///     client.get_library_matches(input).await
/// }
/// ```
pub async fn get_library_matches<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetLibraryMatches)->std::result::Result<GetLibraryMatchesSuccess,GetLibraryMatchesError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.title {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::TitleParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/10" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::GetLibraryMatchesQueryTypeCodec::encode_value(&input.type_).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/11" },e))?});
    if let std::option::Option::Some(value)=&input.include_full_metadata {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::GetLibraryMatchesQueryIncludeFullMetadataCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_ancestor_metadata {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::GetLibraryMatchesQueryIncludeAncestorMetadataCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_alternate_metadata_sources {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::GetLibraryMatchesQueryIncludeAlternateMetadataSourcesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.guid {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::GetLibraryMatchesQueryGuidCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.year {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::GetLibraryMatchesQueryYearCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.path {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::GetLibraryMatchesQueryPathCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.grandparent_title {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::GetLibraryMatchesQueryGrandparentTitleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.grandparent_year {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::GetLibraryMatchesQueryGrandparentYearCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.parent_index {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::GetLibraryMatchesQueryParentIndexCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.index {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::GetLibraryMatchesQueryIndexCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.originally_available_at {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::GetLibraryMatchesQueryOriginallyAvailableAtCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.parent_title {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::GetLibraryMatchesQueryParentTitleCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/parameters/23" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=GetLibraryMatchesStatus200Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200" },e))?;
            let data=crate::codecs::GetLibraryMatchesResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetLibraryMatchesSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetLibraryMatchesError::Api(std::boxed::Box::new(GetLibraryMatchesApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1matches/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetLibraryMatchesError::Api(std::boxed::Box::new(GetLibraryMatchesApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::get_library_matches as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::GetLibraryMatches::new(\"1\".parse::<plex_api::JsonInteger>()?);\n    let response=client.get_library_matches(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
