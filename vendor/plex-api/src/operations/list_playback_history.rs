//! List all playback history (Admin can see all users, others can only see their own). Pagination should be used on this endpoint.  Additionally this endpoint supports &#96;includeFields&#96;, &#96;excludeFields&#96;, &#96;includeElements&#96;, and &#96;excludeElements&#96; parameters.
//! OpenAPI operation: listPlaybackHistory. Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct ListPlaybackHistory {
    /// Pagination start offset. Sent as the query parameter &#96;X-Plex-Container-Start&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/10
    pub x_plex_container_start:std::option::Option<crate::models::ListPlaybackHistoryQueryXPlexContainerStart>,
    /// Pagination page size. Sent as the query parameter &#96;X-Plex-Container-Size&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/11
    pub x_plex_container_size:std::option::Option<crate::models::ListPlaybackHistoryQueryXPlexContainerSize>,
    /// The account id to restrict view history. Sent as the query parameter &#96;accountID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/12
    pub account_id:std::option::Option<crate::models::ListPlaybackHistoryQueryAccountId>,
    /// The time period to restrict history (typically of the form &#96;viewedAt&gt;=12456789&#96;). Sent as the query parameter &#96;viewedAt&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/13
    pub viewed_at:std::option::Option<crate::models::ListPlaybackHistoryQueryViewedAtH761b530c121a56ed>,
    /// The library section id to restrict view history. Sent as the query parameter &#96;librarySectionID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/14
    pub library_section_id:std::option::Option<crate::models::ListPlaybackHistoryQueryLibrarySectionId>,
    /// The metadata item to restrict view history (can provide the id for a show to see all of that show's view history). Note this is translated to &#96;metadata_items.id&#96;, &#96;parents.id&#96;, or &#96;grandparents.id&#96; internally depending on the metadata type. Sent as the query parameter &#96;metadataItemID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/15
    pub metadata_item_id:std::option::Option<crate::models::ListPlaybackHistoryQueryMetadataItemId>,
    /// The field on which to sort. Multiple orderings can be specified separated by &#96;,&#96; and the direction specified following a &#96;:&#96; (&#96;desc&#96; or &#96;asc&#96;; &#96;asc&#96; is assumed if not provided). Note &#96;metadataItemID&#96; may not be used here. Sent as the query parameter &#96;sort&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/16
    pub sort:std::option::Option<crate::models::ListPlaybackHistoryQuerySort>,
    /// Comma-separated list of elements to exclude from the response. Sent as the query parameter &#96;excludeElements&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/17
    pub exclude_elements:std::option::Option<crate::models::ListPlaybackHistoryQueryExcludeElements>,
    /// Comma-separated list of fields to exclude from the response. Sent as the query parameter &#96;excludeFields&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/18
    pub exclude_fields:std::option::Option<crate::models::ListPlaybackHistoryQueryExcludeFields>,
    /// Whitelist of fields to return. Sent as the query parameter &#96;includeFields&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/19
    pub include_fields:std::option::Option<crate::models::ListPlaybackHistoryQueryIncludeFields>,
    /// Whitelist of elements to include. Sent as the query parameter &#96;includeElements&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/20
    pub include_elements:std::option::Option<crate::models::ListPlaybackHistoryQueryIncludeElements>,
    /// Greater-than filter for viewedAt timestamp. Sent as the query parameter &#96;viewedAt&gt;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/21
    pub viewed_at_gt:std::option::Option<crate::models::ListPlaybackHistoryQueryViewedAtH47de844742f8191a>,
    /// Less-than filter for viewedAt timestamp. Sent as the query parameter &#96;viewedAt&lt;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/22
    pub viewed_at_lt:std::option::Option<crate::models::ListPlaybackHistoryQueryViewedAtH51db3acea8f6f7c9>,
    /// Filter by device ID. Sent as the query parameter &#96;deviceID&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/parameters/23
    pub device_id:std::option::Option<crate::models::ListPlaybackHistoryQueryDeviceId>,
}
impl ListPlaybackHistory {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_size:std::option::Option::None,account_id:std::option::Option::None,viewed_at:std::option::Option::None,library_section_id:std::option::Option::None,metadata_item_id:std::option::Option::None,sort:std::option::Option::None,exclude_elements:std::option::Option::None,exclude_fields:std::option::Option::None,include_fields:std::option::Option::None,include_elements:std::option::Option::None,viewed_at_gt:std::option::Option::None,viewed_at_lt:std::option::Option::None,device_id:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::ListPlaybackHistoryQueryXPlexContainerStart)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_size(mut self,value:crate::models::ListPlaybackHistoryQueryXPlexContainerSize)->Self{self.x_plex_container_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_account_id(mut self,value:crate::models::ListPlaybackHistoryQueryAccountId)->Self{self.account_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_viewed_at(mut self,value:crate::models::ListPlaybackHistoryQueryViewedAtH761b530c121a56ed)->Self{self.viewed_at=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_library_section_id(mut self,value:crate::models::ListPlaybackHistoryQueryLibrarySectionId)->Self{self.library_section_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_metadata_item_id(mut self,value:crate::models::ListPlaybackHistoryQueryMetadataItemId)->Self{self.metadata_item_id=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_sort(mut self,value:crate::models::ListPlaybackHistoryQuerySort)->Self{self.sort=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_exclude_elements(mut self,value:crate::models::ListPlaybackHistoryQueryExcludeElements)->Self{self.exclude_elements=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_exclude_fields(mut self,value:crate::models::ListPlaybackHistoryQueryExcludeFields)->Self{self.exclude_fields=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_fields(mut self,value:crate::models::ListPlaybackHistoryQueryIncludeFields)->Self{self.include_fields=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_elements(mut self,value:crate::models::ListPlaybackHistoryQueryIncludeElements)->Self{self.include_elements=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_viewed_at_gt(mut self,value:crate::models::ListPlaybackHistoryQueryViewedAtH47de844742f8191a)->Self{self.viewed_at_gt=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_viewed_at_lt(mut self,value:crate::models::ListPlaybackHistoryQueryViewedAtH51db3acea8f6f7c9)->Self{self.viewed_at_lt=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_device_id(mut self,value:crate::models::ListPlaybackHistoryQueryDeviceId)->Self{self.device_id=std::option::Option::Some(value);self}
}
impl std::default::Default for ListPlaybackHistory{fn default()->Self{Self::new()}}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct ListPlaybackHistoryStatus200Headers {
    /// Wire header X-Plex-Container-Start. Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Start
    pub x_plex_container_start:std::option::Option<crate::models::ListPlaybackHistoryResponse200HeaderXPlexContainerStart>,
    /// Wire header X-Plex-Container-Total-Size. Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Total-Size
    pub x_plex_container_total_size:std::option::Option<crate::models::ListPlaybackHistoryResponse200HeaderXPlexContainerTotalSize>,
}
impl ListPlaybackHistoryStatus200Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_total_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::ListPlaybackHistoryResponse200HeaderXPlexContainerStart)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_total_size(mut self,value:crate::models::ListPlaybackHistoryResponse200HeaderXPlexContainerTotalSize)->Self{self.x_plex_container_total_size=std::option::Option::Some(value);self}
}
impl std::default::Default for ListPlaybackHistoryStatus200Headers{fn default()->Self{Self::new()}}
impl ListPlaybackHistoryStatus200Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.x_plex_container_start {
        let value=crate::codecs::ListPlaybackHistoryResponse200HeaderXPlexContainerStartCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Start".into(),text.into_bytes()));
        }
        if let std::option::Option::Some(value)=&self.x_plex_container_total_size {
        let value=crate::codecs::ListPlaybackHistoryResponse200HeaderXPlexContainerTotalSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Total-Size".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let x_plex_container_start=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::ListPlaybackHistoryResponse200HeaderXPlexContainerStartCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let x_plex_container_total_size=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::ListPlaybackHistoryResponse200HeaderXPlexContainerTotalSizeCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        std::result::Result::Ok(Self{x_plex_container_start,x_plex_container_total_size})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ListPlaybackHistorySuccess {
    /// HTTP 200 application/json. [`crate::models::ListPlaybackHistoryResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::ListPlaybackHistoryResponse200,ListPlaybackHistoryStatus200Headers>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ListPlaybackHistoryApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1status~1sessions~1history~1all/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
}
impl ListPlaybackHistorySuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::ListPlaybackHistoryResponse200,ListPlaybackHistoryStatus200Headers>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::ListPlaybackHistoryResponse200{self.into_response().data}
}
impl std::ops::Deref for ListPlaybackHistorySuccess{type Target=crate::http::ApiResponse<crate::models::ListPlaybackHistoryResponse200,ListPlaybackHistoryStatus200Headers>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for ListPlaybackHistoryApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /status/sessions/history/all",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /status/sessions/history/all",response.status),}}}
impl ListPlaybackHistoryApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,}}
}
impl std::error::Error for ListPlaybackHistoryApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum ListPlaybackHistoryError{Api(std::boxed::Box<ListPlaybackHistoryApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for ListPlaybackHistoryError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl ListPlaybackHistoryError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for ListPlaybackHistoryError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for ListPlaybackHistoryError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"listPlaybackHistory",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get" } },method:"GET",path_template:"/status/sessions/history/all",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/0" },value:"shared user" },crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/security/0/token/1" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/10" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"X-Plex-Container-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"accountID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"viewedAt",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"librarySectionID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/14" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"metadataItemID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"sort",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Array(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"excludeElements",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"excludeFields",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeFields",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeElements",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"viewedAt>",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"viewedAt<",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"deviceID",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute listPlaybackHistory once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::list_playback_history as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::ListPlaybackHistory)->std::result::Result<operation::ListPlaybackHistorySuccess,operation::ListPlaybackHistoryError> {
///     client.list_playback_history(input).await
/// }
/// ```
pub async fn list_playback_history<T:crate::http::Transport>(client:&crate::http::Client<T>,input:ListPlaybackHistory)->std::result::Result<ListPlaybackHistorySuccess,ListPlaybackHistoryError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.x_plex_container_start {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::ListPlaybackHistoryQueryXPlexContainerStartCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_container_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::ListPlaybackHistoryQueryXPlexContainerSizeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.account_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::ListPlaybackHistoryQueryAccountIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.viewed_at {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::ListPlaybackHistoryQueryViewedAtH761b530c121a56edCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/13" },e))?});
    }
    if let std::option::Option::Some(value)=&input.library_section_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::ListPlaybackHistoryQueryLibrarySectionIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/14" },e))?});
    }
    if let std::option::Option::Some(value)=&input.metadata_item_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::ListPlaybackHistoryQueryMetadataItemIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.sort {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::ListPlaybackHistoryQuerySortCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.exclude_elements {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::ListPlaybackHistoryQueryExcludeElementsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.exclude_fields {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::ListPlaybackHistoryQueryExcludeFieldsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_fields {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::ListPlaybackHistoryQueryIncludeFieldsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_elements {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::ListPlaybackHistoryQueryIncludeElementsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.viewed_at_gt {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::ListPlaybackHistoryQueryViewedAtH47de844742f8191aCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.viewed_at_lt {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::ListPlaybackHistoryQueryViewedAtH51db3acea8f6f7c9Codec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.device_id {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::ListPlaybackHistoryQueryDeviceIdCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/parameters/23" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=ListPlaybackHistoryStatus200Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200" },e))?;
            let data=crate::codecs::ListPlaybackHistoryResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(ListPlaybackHistorySuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(ListPlaybackHistoryError::Api(std::boxed::Box::new(ListPlaybackHistoryApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1status~1sessions~1history~1all/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(ListPlaybackHistoryError::Api(std::boxed::Box::new(ListPlaybackHistoryApiError::Status401(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
/// Execute with every optional input absent.
pub async fn list_playback_history_default<T:crate::http::Transport>(client:&crate::http::Client<T>)->std::result::Result<ListPlaybackHistorySuccess,ListPlaybackHistoryError>{list_playback_history(client,ListPlaybackHistory::new()).await}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.list_playback_history_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
