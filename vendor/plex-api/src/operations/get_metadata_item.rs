//! Get one or more metadata items.
//! OpenAPI operation: getMetadataItem. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct GetMetadataItem {
    /// Comma-separated list of IDs. Sent in the path as &#96;ids&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/10
    pub ids:crate::models::GetMetadataItemPathIds,
    /// Determines if file check should be performed asynchronously. An activity is created to indicate progress. Default is false. Sent as the query parameter &#96;asyncCheckFiles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/11
    pub async_check_files:std::option::Option<crate::models::GetMetadataItemQueryAsyncCheckFiles>,
    /// Determines if local media agent refresh should be performed asynchronously. An activity is created to indicate progress. Default is false. Sent as the query parameter &#96;asyncRefreshLocalMediaAgent&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/12
    pub async_refresh_local_media_agent:std::option::Option<crate::models::GetMetadataItemQueryAsyncRefreshLocalMediaAgent>,
    /// Determines if analysis refresh should be performed asynchronously. An activity is created to indicate progress. Default is false. Sent as the query parameter &#96;asyncRefreshAnalysis&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/13
    pub async_refresh_analysis:std::option::Option<crate::models::GetMetadataItemQueryAsyncRefreshAnalysis>,
    /// Determines if file check should be performed synchronously. Specifying &#96;asyncCheckFiles&#96; will cause this option to be ignored. Default is false. Sent as the query parameter &#96;checkFiles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/14
    pub check_files:std::option::Option<crate::models::GetMetadataItemQueryCheckFiles>,
    /// Determines if synchronous local media agent and analysis refresh should be skipped. Specifying async versions will cause synchronous versions to be skipped. Default is false. Sent as the query parameter &#96;skipRefresh&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/15
    pub skip_refresh:std::option::Option<crate::models::GetMetadataItemQuerySkipRefresh>,
    /// Determines if file existence check should be performed synchronously. Specifying &#96;checkFiles&#96; will imply this option. Default is false. Sent as the query parameter &#96;checkFileAvailability&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/16
    pub check_file_availability:std::option::Option<crate::models::GetMetadataItemQueryCheckFileAvailability>,
    /// Add metadata augmentations. An activity is created to indicate progress. Option will be ignored if specified by non-admin or if multiple metadata items are requested. Default is false. Sent as the query parameter &#96;asyncAugmentMetadata&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/17
    pub async_augment_metadata:std::option::Option<crate::models::GetMetadataItemQueryAsyncAugmentMetadata>,
    /// Number of augmentations to add. Requires &#96;asyncAugmentMetadata&#96; to be specified. Sent as the query parameter &#96;augmentCount&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/18
    pub augment_count:std::option::Option<crate::models::GetMetadataItemQueryAugmentCount>,
    /// Include intro/credits markers in the response. Sent as the query parameter &#96;includeMarkers&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/19
    pub include_markers:std::option::Option<crate::models::GetMetadataItemQueryIncludeMarkers>,
    /// Include external GUIDs (e.g. TMDB, TVDB) in the response. Sent as the query parameter &#96;includeGuids&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/20
    pub include_guids:std::option::Option<crate::models::GetMetadataItemQueryIncludeGuids>,
    /// Include chapter data in the response. Sent as the query parameter &#96;includeChapters&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/21
    pub include_chapters:std::option::Option<crate::models::GetMetadataItemQueryIncludeChapters>,
    /// Include external/online media in the response. Sent as the query parameter &#96;includeExternalMedia&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/22
    pub include_external_media:std::option::Option<crate::models::GetMetadataItemQueryIncludeExternalMedia>,
    /// Include trailers, behind-the-scenes, and other extras. Sent as the query parameter &#96;includeExtras&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/23
    pub include_extras:std::option::Option<crate::models::GetMetadataItemQueryIncludeExtras>,
    /// Include related items in the response. Sent as the query parameter &#96;includeRelated&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/24
    pub include_related:std::option::Option<crate::models::GetMetadataItemQueryIncludeRelated>,
    /// Include On Deck status in the response. Sent as the query parameter &#96;includeOnDeck&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/25
    pub include_on_deck:std::option::Option<crate::models::GetMetadataItemQueryIncludeOnDeck>,
    /// Include popular episodes in the response. Sent as the query parameter &#96;includePopularLeaves&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/26
    pub include_popular_leaves:std::option::Option<crate::models::GetMetadataItemQueryIncludePopularLeaves>,
    /// Include user reviews in the response. Sent as the query parameter &#96;includeReviews&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/27
    pub include_reviews:std::option::Option<crate::models::GetMetadataItemQueryIncludeReviews>,
    /// Include radio station data in the response. Sent as the query parameter &#96;includeStations&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/28
    pub include_stations:std::option::Option<crate::models::GetMetadataItemQueryIncludeStations>,
    /// Comma-separated list of elements to exclude from the response. Sent as the query parameter &#96;excludeElements&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/29
    pub exclude_elements:std::option::Option<crate::models::GetMetadataItemQueryExcludeElements>,
    /// Comma-separated list of fields to exclude from the response. Sent as the query parameter &#96;excludeFields&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/parameters/30
    pub exclude_fields:std::option::Option<crate::models::GetMetadataItemQueryExcludeFields>,
}
impl GetMetadataItem {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(ids:crate::models::GetMetadataItemPathIds)->Self { Self{ids:ids,async_check_files:std::option::Option::None,async_refresh_local_media_agent:std::option::Option::None,async_refresh_analysis:std::option::Option::None,check_files:std::option::Option::None,skip_refresh:std::option::Option::None,check_file_availability:std::option::Option::None,async_augment_metadata:std::option::Option::None,augment_count:std::option::Option::None,include_markers:std::option::Option::None,include_guids:std::option::Option::None,include_chapters:std::option::Option::None,include_external_media:std::option::Option::None,include_extras:std::option::Option::None,include_related:std::option::Option::None,include_on_deck:std::option::Option::None,include_popular_leaves:std::option::Option::None,include_reviews:std::option::Option::None,include_stations:std::option::Option::None,exclude_elements:std::option::Option::None,exclude_fields:std::option::Option::None,} }
    #[must_use]
    pub fn with_async_check_files(mut self,value:crate::models::GetMetadataItemQueryAsyncCheckFiles)->Self{self.async_check_files=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_async_refresh_local_media_agent(mut self,value:crate::models::GetMetadataItemQueryAsyncRefreshLocalMediaAgent)->Self{self.async_refresh_local_media_agent=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_async_refresh_analysis(mut self,value:crate::models::GetMetadataItemQueryAsyncRefreshAnalysis)->Self{self.async_refresh_analysis=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_check_files(mut self,value:crate::models::GetMetadataItemQueryCheckFiles)->Self{self.check_files=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_skip_refresh(mut self,value:crate::models::GetMetadataItemQuerySkipRefresh)->Self{self.skip_refresh=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_check_file_availability(mut self,value:crate::models::GetMetadataItemQueryCheckFileAvailability)->Self{self.check_file_availability=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_async_augment_metadata(mut self,value:crate::models::GetMetadataItemQueryAsyncAugmentMetadata)->Self{self.async_augment_metadata=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_augment_count(mut self,value:crate::models::GetMetadataItemQueryAugmentCount)->Self{self.augment_count=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_markers(mut self,value:crate::models::GetMetadataItemQueryIncludeMarkers)->Self{self.include_markers=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_guids(mut self,value:crate::models::GetMetadataItemQueryIncludeGuids)->Self{self.include_guids=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_chapters(mut self,value:crate::models::GetMetadataItemQueryIncludeChapters)->Self{self.include_chapters=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_external_media(mut self,value:crate::models::GetMetadataItemQueryIncludeExternalMedia)->Self{self.include_external_media=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_extras(mut self,value:crate::models::GetMetadataItemQueryIncludeExtras)->Self{self.include_extras=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_related(mut self,value:crate::models::GetMetadataItemQueryIncludeRelated)->Self{self.include_related=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_on_deck(mut self,value:crate::models::GetMetadataItemQueryIncludeOnDeck)->Self{self.include_on_deck=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_popular_leaves(mut self,value:crate::models::GetMetadataItemQueryIncludePopularLeaves)->Self{self.include_popular_leaves=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_reviews(mut self,value:crate::models::GetMetadataItemQueryIncludeReviews)->Self{self.include_reviews=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_stations(mut self,value:crate::models::GetMetadataItemQueryIncludeStations)->Self{self.include_stations=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_exclude_elements(mut self,value:crate::models::GetMetadataItemQueryExcludeElements)->Self{self.exclude_elements=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_exclude_fields(mut self,value:crate::models::GetMetadataItemQueryExcludeFields)->Self{self.exclude_fields=std::option::Option::Some(value);self}
}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct GetMetadataItemStatus200Headers {
    /// Wire header X-Plex-Container-Start. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Start
    pub x_plex_container_start:std::option::Option<crate::models::GetMetadataItemResponse200HeaderXPlexContainerStart>,
    /// Wire header X-Plex-Container-Total-Size. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Total-Size
    pub x_plex_container_total_size:std::option::Option<crate::models::GetMetadataItemResponse200HeaderXPlexContainerTotalSize>,
}
impl GetMetadataItemStatus200Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_total_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::GetMetadataItemResponse200HeaderXPlexContainerStart)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_total_size(mut self,value:crate::models::GetMetadataItemResponse200HeaderXPlexContainerTotalSize)->Self{self.x_plex_container_total_size=std::option::Option::Some(value);self}
}
impl std::default::Default for GetMetadataItemStatus200Headers{fn default()->Self{Self::new()}}
impl GetMetadataItemStatus200Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.x_plex_container_start {
        let value=crate::codecs::GetMetadataItemResponse200HeaderXPlexContainerStartCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Start".into(),text.into_bytes()));
        }
        if let std::option::Option::Some(value)=&self.x_plex_container_total_size {
        let value=crate::codecs::GetMetadataItemResponse200HeaderXPlexContainerTotalSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Total-Size".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let x_plex_container_start=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetMetadataItemResponse200HeaderXPlexContainerStartCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let x_plex_container_total_size=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::GetMetadataItemResponse200HeaderXPlexContainerTotalSizeCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        std::result::Result::Ok(Self{x_plex_container_start,x_plex_container_total_size})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetMetadataItemSuccess {
    /// HTTP 200 application/json. [`crate::models::GetMetadataItemResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::GetMetadataItemResponse200,GetMetadataItemStatus200Headers>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum GetMetadataItemApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1metadata~1{ids}/get/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl GetMetadataItemSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::GetMetadataItemResponse200,GetMetadataItemStatus200Headers>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::GetMetadataItemResponse200{self.into_response().data}
}
impl std::ops::Deref for GetMetadataItemSuccess{type Target=crate::http::ApiResponse<crate::models::GetMetadataItemResponse200,GetMetadataItemStatus200Headers>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for GetMetadataItemApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/metadata/{ids}",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/metadata/{ids}",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/metadata/{ids}",response.status),}}}
impl GetMetadataItemApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for GetMetadataItemApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum GetMetadataItemError{Api(std::boxed::Box<GetMetadataItemApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for GetMetadataItemError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl GetMetadataItemError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for GetMetadataItemError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for GetMetadataItemError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"getMetadataItem",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get" } },method:"GET",path_template:"/library/metadata/{ids}",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"ids",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/10" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Array(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"asyncCheckFiles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"asyncRefreshLocalMediaAgent",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"asyncRefreshAnalysis",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"checkFiles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"skipRefresh",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"checkFileAvailability",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"asyncAugmentMetadata",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"augmentCount",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeMarkers",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeGuids",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeChapters",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeExternalMedia",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeExtras",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeRelated",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/24" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeOnDeck",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/25" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includePopularLeaves",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/26" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeReviews",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/27" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeStations",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/28" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Boolean),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"excludeElements",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/29" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"excludeFields",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/30" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute getMetadataItem once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::get_metadata_item as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::GetMetadataItem)->std::result::Result<operation::GetMetadataItemSuccess,operation::GetMetadataItemError> {
///     client.get_metadata_item(input).await
/// }
/// ```
pub async fn get_metadata_item<T:crate::http::Transport>(client:&crate::http::Client<T>,input:GetMetadataItem)->std::result::Result<GetMetadataItemSuccess,GetMetadataItemError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::GetMetadataItemPathIdsCodec::encode_value(&input.ids).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/10" },e))?});
    if let std::option::Option::Some(value)=&input.async_check_files {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::GetMetadataItemQueryAsyncCheckFilesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.async_refresh_local_media_agent {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::GetMetadataItemQueryAsyncRefreshLocalMediaAgentCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.async_refresh_analysis {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::GetMetadataItemQueryAsyncRefreshAnalysisCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.check_files {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::GetMetadataItemQueryCheckFilesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.skip_refresh {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::GetMetadataItemQuerySkipRefreshCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.check_file_availability {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::GetMetadataItemQueryCheckFileAvailabilityCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.async_augment_metadata {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::GetMetadataItemQueryAsyncAugmentMetadataCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.augment_count {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::GetMetadataItemQueryAugmentCountCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_markers {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::GetMetadataItemQueryIncludeMarkersCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_guids {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::GetMetadataItemQueryIncludeGuidsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_chapters {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::GetMetadataItemQueryIncludeChaptersCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_external_media {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::GetMetadataItemQueryIncludeExternalMediaCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_extras {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::GetMetadataItemQueryIncludeExtrasCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/23" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_related {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[14],value:crate::codecs::GetMetadataItemQueryIncludeRelatedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/24" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_on_deck {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[15],value:crate::codecs::GetMetadataItemQueryIncludeOnDeckCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/25" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_popular_leaves {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[16],value:crate::codecs::GetMetadataItemQueryIncludePopularLeavesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/26" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_reviews {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[17],value:crate::codecs::GetMetadataItemQueryIncludeReviewsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/27" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_stations {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[18],value:crate::codecs::GetMetadataItemQueryIncludeStationsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/28" },e))?});
    }
    if let std::option::Option::Some(value)=&input.exclude_elements {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[19],value:crate::codecs::GetMetadataItemQueryExcludeElementsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/29" },e))?});
    }
    if let std::option::Option::Some(value)=&input.exclude_fields {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[20],value:crate::codecs::GetMetadataItemQueryExcludeFieldsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/parameters/30" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=GetMetadataItemStatus200Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200" },e))?;
            let data=crate::codecs::GetMetadataItemResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(GetMetadataItemSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(GetMetadataItemError::Api(std::boxed::Box::new(GetMetadataItemApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(GetMetadataItemError::Api(std::boxed::Box::new(GetMetadataItemApiError::Status401(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1metadata~1{ids}/get/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(GetMetadataItemError::Api(std::boxed::Box::new(GetMetadataItemApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::get_metadata_item as operation;\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::GetMetadataItem::new(vec![\"x\".into()]);\n    let response=client.get_metadata_item(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
