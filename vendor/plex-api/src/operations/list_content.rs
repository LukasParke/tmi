//! Get the items in a section, potentially filtering them. When &#96;includeCollections=1&#96; is passed, the response may also contain &#96;Collection&#96; items.
//! OpenAPI operation: listContent. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get

/// Typed source input. Optional values start absent; schema defaults are not applied.
#[derive(Debug,Clone)]
pub struct ListContent {
    /// The PMS API version requested by the client. If omitted, the server assumes &#96;0.0&#96;. Use &#96;1.0&#96; for the published PMS API response customization behavior. Sent as the header &#96;X-Plex-Pms-Api-Version&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/10
    pub x_plex_pms_api_version:std::option::Option<crate::models::XPlexPmsApiVersionParameter>,
    /// The index of the first item to return. If not specified, the first item will be returned. If the number of items exceeds the limit, the response will be paginated. By default this is 0. Sent as the query parameter &#96;X-Plex-Container-Start&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/11
    pub x_plex_container_start:std::option::Option<crate::models::XPlexContainerStartParameter>,
    /// The number of items to return. If not specified, all items will be returned. If the number of items exceeds the limit, the response will be paginated. By default this is 50. Sent as the query parameter &#96;X-Plex-Container-Size&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/12
    pub x_plex_container_size:std::option::Option<crate::models::XPlexContainerSizeParameter>,
    /// A querystring-based filtering language used to select subsets of media. Can be provided as an object with typed properties for type safety, or as a string for complex queries with operators and boolean logic. The query supports: - Fields: integer, boolean, tag, string, date, language - Operators: =, !=, ==, !==, &lt;=, &gt;=, &gt;&gt;=, &lt;&lt;= (varies by field type) - Boolean operators: &amp; (AND), , (OR), push/pop (parentheses), or=1 (explicit OR) - Sorting: sort parameter with :desc, :nullsLast modifiers - Grouping: group parameter - Limits: limit parameter Examples: - Object format: &#96;{type: 4, sourceType: 2, title: "24"}&#96; → &#96;type=4&amp;sourceType=2&amp;title=24&#96; - String format: &#96;type=4&amp;sourceType=2&amp;title==24&#96; - type = 4 AND sourceType = 2 AND title = "24" - Complex: &#96;push=1&amp;index=1&amp;or=1&amp;rating=2&amp;pop=1&amp;duration=10&#96; - (index = 1 OR rating = 2) AND duration = 10 See &#91;API Info section&#93;(#section/API-Info/Media-Queries) for detailed information on building media queries. Sent as the query parameter &#96;mediaQuery&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/13
    pub media_query:std::option::Option<crate::models::MediaQueryParameter>,
    /// The id of the section. Sent in the path as &#96;sectionId&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/14
    pub section_id:crate::models::ListContentPathSectionId,
    /// Return current items whose updatedAt is strictly greater than this Unix timestamp in seconds. The query key is updatedAt&gt;&gt; (URL-encoded as updatedAt%3E%3E), for example updatedAt%3E%3E=1792000000. Items updated exactly at the supplied timestamp are excluded; overlap polling windows and deduplicate ratingKey values to avoid missing same-second updates. Verified for movies, episodes, and tracks on PMS 1.43.4.10903. Support on other server versions and library types may vary. This filters current items, not a durable change log: deleted items are not returned, and it does not guarantee that every file, part, or stream change updates the parent timestamp. Sent as the query parameter &#96;updatedAt&gt;&gt;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/15
    pub updated_at_gt_gt:std::option::Option<crate::models::ListContentQueryUpdatedAtHeb0e8e3bdbb3904d>,
    /// Return current items whose updatedAt is strictly less than this Unix timestamp in seconds. The query key is updatedAt&lt;&lt; (URL-encoded as updatedAt%3C%3C), for example updatedAt%3C%3C=1792054845. Items updated exactly at the supplied timestamp are excluded. Combine with updatedAt&gt;&gt; to request a bounded interval; both conditions must match. Verified for movies on PMS 1.43.4.10903. Support on other server versions and library types may vary. This filters current items and does not provide an atomic snapshot, a replay cursor, or deleted items. Sent as the query parameter &#96;updatedAt&lt;&lt;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/16
    pub updated_at_lt_lt:std::option::Option<crate::models::ListContentQueryUpdatedAtH3e9890e94897a08e>,
    /// Return current items whose addedAt is strictly greater than this Unix timestamp in seconds. The query key is addedAt&gt;&gt; (URL-encoded as addedAt%3E%3E), for example addedAt%3E%3E=1791200000. Items added exactly at the supplied timestamp are excluded; overlap polling windows and deduplicate ratingKey values to avoid missing same-second additions. Verified for movies on PMS 1.43.4.10903. Support on other server versions and library types may vary. This filters surviving additions only; it does not identify later metadata updates or deleted items. Sent as the query parameter &#96;addedAt&gt;&gt;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/17
    pub added_at_gt_gt:std::option::Option<crate::models::ListContentQueryAddedAtH21b24bb67f138da3>,
    /// Return current items whose addedAt is strictly less than this Unix timestamp in seconds. The query key is addedAt&lt;&lt; (URL-encoded as addedAt%3C%3C), for example addedAt%3C%3C=1791252847. Items added exactly at the supplied timestamp are excluded. Combine with addedAt&gt;&gt; to request a bounded interval; both conditions must match. Support on server versions and library types may vary. This filters surviving additions only; it does not identify later metadata updates or deleted items, or provide an atomic snapshot. Sent as the query parameter &#96;addedAt&lt;&lt;&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/18
    pub added_at_lt_lt:std::option::Option<crate::models::ListContentQueryAddedAtH99f1b5a0a3326814>,
    /// Adds the Meta object to the response. Sent as the query parameter &#96;includeMeta&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/19
    pub include_meta:std::option::Option<crate::models::ListContentQueryIncludeMeta>,
    /// Adds the Guid object to the response. Sent as the query parameter &#96;includeGuids&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/20
    pub include_guids:std::option::Option<crate::models::ListContentQueryIncludeGuids>,
    /// Include collection items in results. Sent as the query parameter &#96;includeCollections&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/21
    pub include_collections:std::option::Option<crate::models::ListContentQueryIncludeCollections>,
    /// Include external or online media. Sent as the query parameter &#96;includeExternalMedia&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/22
    pub include_external_media:std::option::Option<crate::models::ListContentQueryIncludeExternalMedia>,
    /// Include advanced settings. Sent as the query parameter &#96;includeAdvanced&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/23
    pub include_advanced:std::option::Option<crate::models::ListContentQueryIncludeAdvanced>,
    /// Verify file existence. Sent as the query parameter &#96;checkFiles&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/24
    pub check_files:std::option::Option<crate::models::ListContentQueryCheckFiles>,
    /// Include related items. Sent as the query parameter &#96;includeRelated&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/25
    pub include_related:std::option::Option<crate::models::ListContentQueryIncludeRelated>,
    /// Include trailers, behind-the-scenes, etc. Sent as the query parameter &#96;includeExtras&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/26
    pub include_extras:std::option::Option<crate::models::ListContentQueryIncludeExtras>,
    /// Include popular episodes. Sent as the query parameter &#96;includePopularLeaves&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/27
    pub include_popular_leaves:std::option::Option<crate::models::ListContentQueryIncludePopularLeaves>,
    /// Include concert items. Sent as the query parameter &#96;includeConcerts&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/28
    pub include_concerts:std::option::Option<crate::models::ListContentQueryIncludeConcerts>,
    /// Include On Deck status. Sent as the query parameter &#96;includeOnDeck&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/29
    pub include_on_deck:std::option::Option<crate::models::ListContentQueryIncludeOnDeck>,
    /// Include chapter markers. Sent as the query parameter &#96;includeChapters&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/30
    pub include_chapters:std::option::Option<crate::models::ListContentQueryIncludeChapters>,
    /// Include user preferences. Sent as the query parameter &#96;includePreferences&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/31
    pub include_preferences:std::option::Option<crate::models::ListContentQueryIncludePreferences>,
    /// Include bandwidth info. Sent as the query parameter &#96;includeBandwidths&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/32
    pub include_bandwidths:std::option::Option<crate::models::ListContentQueryIncludeBandwidths>,
    /// Include loudness ramp data. Sent as the query parameter &#96;includeLoudnessRamps&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/33
    pub include_loudness_ramps:std::option::Option<crate::models::ListContentQueryIncludeLoudnessRamps>,
    /// Include radio station data. Sent as the query parameter &#96;includeStations&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/34
    pub include_stations:std::option::Option<crate::models::ListContentQueryIncludeStations>,
    /// Include external GUIDs. Sent as the query parameter &#96;includeExternalIds&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/35
    pub include_external_ids:std::option::Option<crate::models::ListContentQueryIncludeExternalIds>,
    /// Include user reviews. Sent as the query parameter &#96;includeReviews&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/36
    pub include_reviews:std::option::Option<crate::models::ListContentQueryIncludeReviews>,
    /// Include full credits. Sent as the query parameter &#96;includeCredits&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/37
    pub include_credits:std::option::Option<crate::models::ListContentQueryIncludeCredits>,
    /// Force inclusion of artwork fields. Sent as the query parameter &#96;includeArt&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/38
    pub include_art:std::option::Option<crate::models::ListContentQueryIncludeArt>,
    /// Force inclusion of thumbnail fields. Sent as the query parameter &#96;includeThumb&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/39
    pub include_thumb:std::option::Option<crate::models::ListContentQueryIncludeThumb>,
    /// Force inclusion of banner fields. Sent as the query parameter &#96;includeBanner&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/40
    pub include_banner:std::option::Option<crate::models::ListContentQueryIncludeBanner>,
    /// Force inclusion of theme fields. Sent as the query parameter &#96;includeTheme&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/41
    pub include_theme:std::option::Option<crate::models::ListContentQueryIncludeTheme>,
    /// Comma-separated whitelist of fields to return. With PMS API version 1.0.0 or later, this projection also applies to container attributes. Include size,totalSize,offset alongside item fields when paging, for example ratingKey,updatedAt,size,totalSize,offset. Otherwise the response may omit the pagination attributes needed to determine whether the complete result has been retrieved. This does not necessarily remove nested elements; use excludeElements to request their exclusion. Sent as the query parameter &#96;includeFields&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/42
    pub include_fields:std::option::Option<crate::models::ListContentQueryIncludeFields>,
    /// Blacklist of fields to omit. Sent as the query parameter &#96;excludeFields&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/43
    pub exclude_fields:std::option::Option<crate::models::ListContentQueryExcludeFields>,
    /// Async metadata augmentation. Sent as the query parameter &#96;asyncAugmentMetadata&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/44
    pub async_augment_metadata:std::option::Option<crate::models::ListContentQueryAsyncAugmentMetadata>,
    /// Async local media agent refresh. Sent as the query parameter &#96;asyncRefreshLocalMediaAgent&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/45
    pub async_refresh_local_media_agent:std::option::Option<crate::models::ListContentQueryAsyncRefreshLocalMediaAgent>,
    /// Bypass cache. Sent as the query parameter &#96;nocache&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/46
    pub nocache:std::option::Option<crate::models::ListContentQueryNocache>,
    /// Skip synchronous refresh. Sent as the query parameter &#96;skipRefresh&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/47
    pub skip_refresh:std::option::Option<crate::models::ListContentQuerySkipRefresh>,
    /// Comma-separated list of optional elements to add to the response. Use &#96;Stream&#96; to request stream metadata within returned media parts. Unlike &#96;includeElements&#96;, this adds optional elements without excluding the normal response elements. Sent as the query parameter &#96;includeOptionalElements&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/48
    pub include_optional_elements:std::option::Option<crate::models::ListContentQueryIncludeOptionalElements>,
    /// Comma-separated list of elements to exclude from the response. Sent as the query parameter &#96;excludeElements&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/49
    pub exclude_elements:std::option::Option<crate::models::ListContentQueryExcludeElements>,
    /// General filtering expression. Sent as the query parameter &#96;filters&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/50
    pub filters:std::option::Option<crate::models::ListContentQueryFilters>,
    /// Filter to unwatched only (1 = true). Sent as the query parameter &#96;unwatched&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/51
    pub unwatched:std::option::Option<crate::models::ListContentQueryUnwatched>,
    /// Filter by genre. Sent as the query parameter &#96;genre&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/52
    pub genre:std::option::Option<crate::models::ListContentQueryGenre>,
    /// Filter by studio. Sent as the query parameter &#96;studio&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/53
    pub studio:std::option::Option<crate::models::ListContentQueryStudio>,
    /// Filter by content rating. Sent as the query parameter &#96;contentRating&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/54
    pub content_rating:std::option::Option<crate::models::ListContentQueryContentRating>,
    /// Filter by resolution. Sent as the query parameter &#96;resolution&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/55
    pub resolution:std::option::Option<crate::models::ListContentQueryResolution>,
    /// Filter by year. Sent as the query parameter &#96;year&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/56
    pub year:std::option::Option<crate::models::ListContentQueryYear>,
    /// Filter by first character of title. Sent as the query parameter &#96;firstCharacter&#96;.
    ///
    /// Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/parameters/57
    pub first_character:std::option::Option<crate::models::ListContentQueryFirstCharacter>,
}
impl ListContent {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new(section_id:crate::models::ListContentPathSectionId)->Self { Self{x_plex_pms_api_version:std::option::Option::None,x_plex_container_start:std::option::Option::None,x_plex_container_size:std::option::Option::None,media_query:std::option::Option::None,section_id:section_id,updated_at_gt_gt:std::option::Option::None,updated_at_lt_lt:std::option::Option::None,added_at_gt_gt:std::option::Option::None,added_at_lt_lt:std::option::Option::None,include_meta:std::option::Option::None,include_guids:std::option::Option::None,include_collections:std::option::Option::None,include_external_media:std::option::Option::None,include_advanced:std::option::Option::None,check_files:std::option::Option::None,include_related:std::option::Option::None,include_extras:std::option::Option::None,include_popular_leaves:std::option::Option::None,include_concerts:std::option::Option::None,include_on_deck:std::option::Option::None,include_chapters:std::option::Option::None,include_preferences:std::option::Option::None,include_bandwidths:std::option::Option::None,include_loudness_ramps:std::option::Option::None,include_stations:std::option::Option::None,include_external_ids:std::option::Option::None,include_reviews:std::option::Option::None,include_credits:std::option::Option::None,include_art:std::option::Option::None,include_thumb:std::option::Option::None,include_banner:std::option::Option::None,include_theme:std::option::Option::None,include_fields:std::option::Option::None,exclude_fields:std::option::Option::None,async_augment_metadata:std::option::Option::None,async_refresh_local_media_agent:std::option::Option::None,nocache:std::option::Option::None,skip_refresh:std::option::Option::None,include_optional_elements:std::option::Option::None,exclude_elements:std::option::Option::None,filters:std::option::Option::None,unwatched:std::option::Option::None,genre:std::option::Option::None,studio:std::option::Option::None,content_rating:std::option::Option::None,resolution:std::option::Option::None,year:std::option::Option::None,first_character:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_pms_api_version(mut self,value:crate::models::XPlexPmsApiVersionParameter)->Self{self.x_plex_pms_api_version=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::XPlexContainerStartParameter)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_size(mut self,value:crate::models::XPlexContainerSizeParameter)->Self{self.x_plex_container_size=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_media_query(mut self,value:crate::models::MediaQueryParameter)->Self{self.media_query=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_updated_at_gt_gt(mut self,value:crate::models::ListContentQueryUpdatedAtHeb0e8e3bdbb3904d)->Self{self.updated_at_gt_gt=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_updated_at_lt_lt(mut self,value:crate::models::ListContentQueryUpdatedAtH3e9890e94897a08e)->Self{self.updated_at_lt_lt=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_added_at_gt_gt(mut self,value:crate::models::ListContentQueryAddedAtH21b24bb67f138da3)->Self{self.added_at_gt_gt=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_added_at_lt_lt(mut self,value:crate::models::ListContentQueryAddedAtH99f1b5a0a3326814)->Self{self.added_at_lt_lt=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_meta(mut self,value:crate::models::ListContentQueryIncludeMeta)->Self{self.include_meta=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_guids(mut self,value:crate::models::ListContentQueryIncludeGuids)->Self{self.include_guids=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_collections(mut self,value:crate::models::ListContentQueryIncludeCollections)->Self{self.include_collections=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_external_media(mut self,value:crate::models::ListContentQueryIncludeExternalMedia)->Self{self.include_external_media=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_advanced(mut self,value:crate::models::ListContentQueryIncludeAdvanced)->Self{self.include_advanced=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_check_files(mut self,value:crate::models::ListContentQueryCheckFiles)->Self{self.check_files=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_related(mut self,value:crate::models::ListContentQueryIncludeRelated)->Self{self.include_related=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_extras(mut self,value:crate::models::ListContentQueryIncludeExtras)->Self{self.include_extras=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_popular_leaves(mut self,value:crate::models::ListContentQueryIncludePopularLeaves)->Self{self.include_popular_leaves=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_concerts(mut self,value:crate::models::ListContentQueryIncludeConcerts)->Self{self.include_concerts=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_on_deck(mut self,value:crate::models::ListContentQueryIncludeOnDeck)->Self{self.include_on_deck=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_chapters(mut self,value:crate::models::ListContentQueryIncludeChapters)->Self{self.include_chapters=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_preferences(mut self,value:crate::models::ListContentQueryIncludePreferences)->Self{self.include_preferences=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_bandwidths(mut self,value:crate::models::ListContentQueryIncludeBandwidths)->Self{self.include_bandwidths=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_loudness_ramps(mut self,value:crate::models::ListContentQueryIncludeLoudnessRamps)->Self{self.include_loudness_ramps=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_stations(mut self,value:crate::models::ListContentQueryIncludeStations)->Self{self.include_stations=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_external_ids(mut self,value:crate::models::ListContentQueryIncludeExternalIds)->Self{self.include_external_ids=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_reviews(mut self,value:crate::models::ListContentQueryIncludeReviews)->Self{self.include_reviews=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_credits(mut self,value:crate::models::ListContentQueryIncludeCredits)->Self{self.include_credits=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_art(mut self,value:crate::models::ListContentQueryIncludeArt)->Self{self.include_art=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_thumb(mut self,value:crate::models::ListContentQueryIncludeThumb)->Self{self.include_thumb=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_banner(mut self,value:crate::models::ListContentQueryIncludeBanner)->Self{self.include_banner=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_theme(mut self,value:crate::models::ListContentQueryIncludeTheme)->Self{self.include_theme=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_fields(mut self,value:crate::models::ListContentQueryIncludeFields)->Self{self.include_fields=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_exclude_fields(mut self,value:crate::models::ListContentQueryExcludeFields)->Self{self.exclude_fields=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_async_augment_metadata(mut self,value:crate::models::ListContentQueryAsyncAugmentMetadata)->Self{self.async_augment_metadata=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_async_refresh_local_media_agent(mut self,value:crate::models::ListContentQueryAsyncRefreshLocalMediaAgent)->Self{self.async_refresh_local_media_agent=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_nocache(mut self,value:crate::models::ListContentQueryNocache)->Self{self.nocache=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_skip_refresh(mut self,value:crate::models::ListContentQuerySkipRefresh)->Self{self.skip_refresh=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_include_optional_elements(mut self,value:crate::models::ListContentQueryIncludeOptionalElements)->Self{self.include_optional_elements=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_exclude_elements(mut self,value:crate::models::ListContentQueryExcludeElements)->Self{self.exclude_elements=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_filters(mut self,value:crate::models::ListContentQueryFilters)->Self{self.filters=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_unwatched(mut self,value:crate::models::ListContentQueryUnwatched)->Self{self.unwatched=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_genre(mut self,value:crate::models::ListContentQueryGenre)->Self{self.genre=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_studio(mut self,value:crate::models::ListContentQueryStudio)->Self{self.studio=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_content_rating(mut self,value:crate::models::ListContentQueryContentRating)->Self{self.content_rating=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_resolution(mut self,value:crate::models::ListContentQueryResolution)->Self{self.resolution=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_year(mut self,value:crate::models::ListContentQueryYear)->Self{self.year=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_first_character(mut self,value:crate::models::ListContentQueryFirstCharacter)->Self{self.first_character=std::option::Option::Some(value);self}
}
/// Typed declared headers, with their original source-bound codecs.
#[derive(Debug,Clone)]
pub struct ListContentStatus200Headers {
    /// Wire header X-Plex-Container-Start. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Start
    pub x_plex_container_start:std::option::Option<crate::models::XPlexContainerStartHeader>,
    /// Wire header X-Plex-Container-Total-Size. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Total-Size
    pub x_plex_container_total_size:std::option::Option<crate::models::XPlexContainerTotalSizeHeader>,
}
impl ListContentStatus200Headers {
    /// Construct required inputs; optional inputs start absent.
    #[must_use]
    pub fn new()->Self { Self{x_plex_container_start:std::option::Option::None,x_plex_container_total_size:std::option::Option::None,} }
    #[must_use]
    pub fn with_x_plex_container_start(mut self,value:crate::models::XPlexContainerStartHeader)->Self{self.x_plex_container_start=std::option::Option::Some(value);self}
    #[must_use]
    pub fn with_x_plex_container_total_size(mut self,value:crate::models::XPlexContainerTotalSizeHeader)->Self{self.x_plex_container_total_size=std::option::Option::Some(value);self}
}
impl std::default::Default for ListContentStatus200Headers{fn default()->Self{Self::new()}}
impl ListContentStatus200Headers {
    /// Encode each mutable native header through its bound codec.
    pub fn to_headers(&self)->std::result::Result<crate::http::Headers,crate::http::SdkError> {
        let mut headers=std::vec::Vec::new();
        if let std::option::Option::Some(value)=&self.x_plex_container_start {
        let value=crate::codecs::XPlexContainerStartHeaderCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Start".into(),text.into_bytes()));
        }
        if let std::option::Option::Some(value)=&self.x_plex_container_total_size {
        let value=crate::codecs::XPlexContainerTotalSizeHeaderCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        let text=crate::http::serialize_parameter(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},&value,OPERATION.limits.header,OPERATION.json_limits)?;
        headers.push(("X-Plex-Container-Total-Size".into(),text.into_bytes()));
        }
        crate::http::check_headers(OPERATION.source,OPERATION.source,&headers,OPERATION.limits.header,false)?;
        std::result::Result::Ok(headers)
    }
    /// Decode declared headers, enforcing presence and rejecting ambiguous repetition.
    pub fn from_headers(headers:&crate::http::Headers)->std::result::Result<Self,crate::http::SdkError> {
        let x_plex_container_start=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Start" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::XPlexContainerStartHeaderCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Start" },e))?;
        let x_plex_container_total_size=crate::http::decode_header(OPERATION.source,&crate::http::Parameter {name:"X-Plex-Container-Total-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::None}},headers,OPERATION.json_limits)?.map(crate::codecs::XPlexContainerTotalSizeHeaderCodec::decode_value).transpose().map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/headers/X-Plex-Container-Total-Size" },e))?;
        std::result::Result::Ok(Self{x_plex_container_start,x_plex_container_total_size})
    }
}
/// Native successful alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ListContentSuccess {
    /// HTTP 200 application/json. [`crate::models::ListContentResponse200`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/responses/200
    Status200(crate::http::ApiResponse<crate::models::ListContentResponse200,ListContentStatus200Headers>),
}
/// Native declared error alternatives. Default responses are classified by the actual status.
#[derive(Debug)]
pub enum ListContentApiError {
    /// HTTP 400 text/html. [`crate::models::Response400TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/responses/400
    Status400(crate::http::ApiResponse<crate::models::Response400TextHtml,()>),
    /// HTTP 401 text/html. [`crate::models::Response401TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/responses/401
    Status401(crate::http::ApiResponse<crate::models::Response401TextHtml,()>),
    /// HTTP 404 text/html. [`crate::models::Response404TextHtml`]. Source: file:///plex-api-spec.yaml#/paths/~1library~1sections~1{sectionId}~1all/get/responses/404
    Status404(crate::http::ApiResponse<crate::models::Response404TextHtml,()>),
}
impl ListContentSuccess {
    /// Consume the sole successful alternative without a match.
    pub fn into_response(self)->crate::http::ApiResponse<crate::models::ListContentResponse200,ListContentStatus200Headers>{match self{Self::Status200(response)=>response}}
    pub fn into_data(self)->crate::models::ListContentResponse200{self.into_response().data}
}
impl std::ops::Deref for ListContentSuccess{type Target=crate::http::ApiResponse<crate::models::ListContentResponse200,ListContentStatus200Headers>;fn deref(&self)->&Self::Target{match self{Self::Status200(response)=>response}}}
impl std::fmt::Display for ListContentApiError {fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {match self{Self::Status400(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/sections/{sectionId}/all",response.status),Self::Status401(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/sections/{sectionId}/all",response.status),Self::Status404(response)=>write!(f,"{}: the server answered with HTTP {}","GET /library/sections/{sectionId}/all",response.status),}}}
impl ListContentApiError {
    /// The HTTP status the server answered with.
    #[must_use]
    pub fn status(&self)->u16{match self{Self::Status400(response)=>response.status,Self::Status401(response)=>response.status,Self::Status404(response)=>response.status,}}
}
impl std::error::Error for ListContentApiError {}
/// Boxed native API alternatives or a source-linked SDK failure.
#[derive(Debug)]
pub enum ListContentError{Api(std::boxed::Box<ListContentApiError>),Sdk(std::boxed::Box<crate::http::SdkError>)}
impl std::convert::From<crate::http::SdkError> for ListContentError{fn from(error:crate::http::SdkError)->Self{Self::Sdk(std::boxed::Box::new(error))}}
impl ListContentError{
    /// The HTTP status, when the server answered.
    #[must_use]
    pub fn status(&self)->std::option::Option<u16>{match self{Self::Api(e)=>std::option::Option::Some(e.status()),Self::Sdk(e)=>e.status}}
}
impl std::fmt::Display for ListContentError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Api(e)=>std::fmt::Display::fmt(e,f),Self::Sdk(e)=>std::fmt::Display::fmt(e,f)}}}
impl std::error::Error for ListContentError{fn source(&self)->std::option::Option<&(dyn std::error::Error+'static)>{match self{Self::Api(e)=>std::option::Option::Some(e.as_ref()),Self::Sdk(e)=>std::option::Option::Some(e.as_ref())}}}
/// Source-backed protocol and metadata for this operation.
pub static OPERATION:crate::http::Operation=crate::http::Operation {operation_id:"listContent",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get" },provenance:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get" } },method:"GET",path_template:"/library/sections/{sectionId}/all",servers:&[crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0" } }),template:"{protocol}://{host}:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host" },name:"host",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/default" },value:"localhost" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/host/description" },value:"The Host of the PMS.\nIf using on a local network, this is the internal IP address of the server hosting the PMS.\nIf using on an external network, this is the external IP address for your network, and requires port forwarding.\nIf using a reverse proxy, this would be the external DNS domain for your network, and requires the proxy handle port forwarding." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`).\nIf using a reverse proxy, this would be the port number configured on the proxy." })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol" },name:"protocol",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/default" },value:"http" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/0/variables/protocol/description" },value:"The network protocol to use. Typically (`http` or `https`)" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1" } }),template:"{full_server_url}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url" },name:"full_server_url",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/default" },value:"http://localhost:32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/1/variables/full_server_url/description" },value:"The full manual URL to access the PMS" })}]},crate::http::Server {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },document_base:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "" },provenance:std::option::Option::Some(crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2" } }),template:"https://{IP-description}.{identifier}.plex.direct:{port}",name:std::option::Option::None,description:std::option::Option::None,variables:&[crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description" },name:"IP-description",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/default" },value:"1-2-3-4" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/IP-description/description" },value:"A `-` separated string of the IPv4 or IPv6 address components" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier" },name:"identifier",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/default" },value:"0123456789abcdef0123456789abcdef" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/identifier/description" },value:"The unique identifier of this particular PMS" })},crate::http::ServerVariable {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port" },name:"port",default:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/default" },value:"32400" },values:&[],description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/servers/2/variables/port/description" },value:"The Port number configured on the PMS. Typically (`32400`)." })}]}],security:crate::http::Security::Alternatives(&[crate::http::SecurityAlternative {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/security/0" },requirements:&[crate::http::CredentialRequirement {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/security/0/token" },name:"token",scheme:crate::http::Provenance { use_site:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },terminal:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" } },permissions:crate::http::Permissions::Roles(&[crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/security/0/token/0" },value:"admin" }]),kind:crate::http::CredentialKind::ApiKey {location:crate::http::ParameterLocation::Header,name:crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/name" },value:"X-Plex-Token" }},description:std::option::Option::Some(crate::http::LocatedText { source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token/description" },value:"The token which identifies the user accessing the PMS. This can be either:\n- A traditional access token obtained from plex.tv\n- A JWT token obtained through the JWT authentication flow\n\nJWT tokens provide better security with:\n- Short-lived tokens (7 days expiration)\n- Public-key cryptography (ED25519)\n- Better clock synchronization\n- Individual device revocation capability" })}]}]),parameters:&[crate::http::Parameter {name:"X-Plex-Pms-Api-Version",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/10" },location:crate::http::ParameterLocation::Header,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::None}},crate::http::Parameter {name:"X-Plex-Container-Start",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/11" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"X-Plex-Container-Size",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/12" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"mediaQuery",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/13" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Object {properties:&[("group",crate::http::ScalarType::String),("limit",crate::http::ScalarType::Integer),("sort",crate::http::ScalarType::String),("sourceType",crate::http::ScalarType::Integer),("type",crate::http::ScalarType::Integer)],additional:crate::http::AdditionalScalars::Forbidden},encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"sectionId",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/14" },location:crate::http::ParameterLocation::Path,required:true,serialization:crate::http::Serialization::Style {style:crate::http::Style::Simple,explode:false,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"updatedAt>>",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/15" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"updatedAt<<",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/16" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"addedAt>>",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/17" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"addedAt<<",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/18" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeMeta",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/19" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeGuids",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/20" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeCollections",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/21" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeExternalMedia",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/22" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeAdvanced",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/23" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"checkFiles",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/24" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeRelated",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/25" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeExtras",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/26" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includePopularLeaves",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/27" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeConcerts",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/28" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeOnDeck",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/29" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeChapters",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/30" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includePreferences",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/31" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeBandwidths",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/32" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeLoudnessRamps",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/33" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeStations",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/34" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeExternalIds",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/35" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeReviews",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/36" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeCredits",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/37" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeArt",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/38" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeThumb",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/39" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeBanner",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/40" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeTheme",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/41" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeFields",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/42" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"excludeFields",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/43" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"asyncAugmentMetadata",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/44" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"asyncRefreshLocalMediaAgent",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/45" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"nocache",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/46" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"skipRefresh",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/47" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"includeOptionalElements",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/48" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"excludeElements",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/49" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"filters",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/50" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"unwatched",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/51" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"genre",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/52" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"studio",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/53" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"contentRating",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/54" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"resolution",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/55" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"year",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/56" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::Integer),encoding:crate::http::PercentEncoding::UriComponent}},crate::http::Parameter {name:"firstCharacter",source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/57" },location:crate::http::ParameterLocation::Query,required:false,serialization:crate::http::Serialization::Style {style:crate::http::Style::Form,explode:true,shape:crate::http::Shape::Scalar(crate::http::ScalarType::String),encoding:crate::http::PercentEncoding::UriComponent}}],request_media:&[],responses:&[crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200" },status:crate::http::Status::Exact(200),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200/content/application~1json" },declared:"application/json",range:crate::http::MediaRange::Concrete("application","json"),parameters:&[],kind:crate::http::MediaKind::Json}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/400" },status:crate::http::Status::Exact(400),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/400/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/401" },status:crate::http::Status::Exact(401),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/401/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]},crate::http::ResponseSpec {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/404" },status:crate::http::Status::Exact(404),media:&[crate::http::Media {source:crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/responses/404/content/text~1html" },declared:"text/html",range:crate::http::MediaRange::Concrete("text","html"),parameters:&[],kind:crate::http::MediaKind::Text}],links:&[]}],accept:"application/json, text/html",limits:crate::http::Limits{request:33554432,response:33554432,part:33554432,item:1048576,chunk:33554432,header:65536},json_limits:crate::JsonLimits{max_input_bytes:33554432,max_output_bytes:33554432,max_depth:128,max_work:134217728},retries:Some(2)};
/// Execute listContent once with validated native inputs. Drop the future or returned item stream to cancel.
///
/// ```no_run
/// use plex_api::{Client,http::Transport};
/// use plex_api::operations::list_content as operation;
/// 
/// pub async fn call_operation<T:Transport>(client:&Client<T>,input:operation::ListContent)->std::result::Result<operation::ListContentSuccess,operation::ListContentError> {
///     client.list_content(input).await
/// }
/// ```
pub async fn list_content<T:crate::http::Transport>(client:&crate::http::Client<T>,input:ListContent)->std::result::Result<ListContentSuccess,ListContentError>{
    let limits=client.limits(&OPERATION)?;
    let mut parameters=std::vec::Vec::new();
    if let std::option::Option::Some(value)=&input.x_plex_pms_api_version {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[0],value:crate::codecs::XPlexPmsApiVersionParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/10" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_container_start {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[1],value:crate::codecs::XPlexContainerStartParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/11" },e))?});
    }
    if let std::option::Option::Some(value)=&input.x_plex_container_size {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[2],value:crate::codecs::XPlexContainerSizeParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/12" },e))?});
    }
    if let std::option::Option::Some(value)=&input.media_query {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[3],value:crate::codecs::MediaQueryParameterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/13" },e))?});
    }
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[4],value:crate::codecs::ListContentPathSectionIdCodec::encode_value(&input.section_id).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/14" },e))?});
    if let std::option::Option::Some(value)=&input.updated_at_gt_gt {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[5],value:crate::codecs::ListContentQueryUpdatedAtHeb0e8e3bdbb3904dCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/15" },e))?});
    }
    if let std::option::Option::Some(value)=&input.updated_at_lt_lt {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[6],value:crate::codecs::ListContentQueryUpdatedAtH3e9890e94897a08eCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/16" },e))?});
    }
    if let std::option::Option::Some(value)=&input.added_at_gt_gt {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[7],value:crate::codecs::ListContentQueryAddedAtH21b24bb67f138da3Codec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/17" },e))?});
    }
    if let std::option::Option::Some(value)=&input.added_at_lt_lt {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[8],value:crate::codecs::ListContentQueryAddedAtH99f1b5a0a3326814Codec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/18" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_meta {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[9],value:crate::codecs::ListContentQueryIncludeMetaCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/19" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_guids {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[10],value:crate::codecs::ListContentQueryIncludeGuidsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/20" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_collections {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[11],value:crate::codecs::ListContentQueryIncludeCollectionsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/21" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_external_media {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[12],value:crate::codecs::ListContentQueryIncludeExternalMediaCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/22" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_advanced {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[13],value:crate::codecs::ListContentQueryIncludeAdvancedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/23" },e))?});
    }
    if let std::option::Option::Some(value)=&input.check_files {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[14],value:crate::codecs::ListContentQueryCheckFilesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/24" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_related {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[15],value:crate::codecs::ListContentQueryIncludeRelatedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/25" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_extras {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[16],value:crate::codecs::ListContentQueryIncludeExtrasCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/26" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_popular_leaves {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[17],value:crate::codecs::ListContentQueryIncludePopularLeavesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/27" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_concerts {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[18],value:crate::codecs::ListContentQueryIncludeConcertsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/28" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_on_deck {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[19],value:crate::codecs::ListContentQueryIncludeOnDeckCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/29" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_chapters {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[20],value:crate::codecs::ListContentQueryIncludeChaptersCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/30" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_preferences {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[21],value:crate::codecs::ListContentQueryIncludePreferencesCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/31" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_bandwidths {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[22],value:crate::codecs::ListContentQueryIncludeBandwidthsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/32" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_loudness_ramps {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[23],value:crate::codecs::ListContentQueryIncludeLoudnessRampsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/33" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_stations {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[24],value:crate::codecs::ListContentQueryIncludeStationsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/34" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_external_ids {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[25],value:crate::codecs::ListContentQueryIncludeExternalIdsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/35" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_reviews {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[26],value:crate::codecs::ListContentQueryIncludeReviewsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/36" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_credits {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[27],value:crate::codecs::ListContentQueryIncludeCreditsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/37" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_art {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[28],value:crate::codecs::ListContentQueryIncludeArtCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/38" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_thumb {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[29],value:crate::codecs::ListContentQueryIncludeThumbCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/39" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_banner {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[30],value:crate::codecs::ListContentQueryIncludeBannerCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/40" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_theme {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[31],value:crate::codecs::ListContentQueryIncludeThemeCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/41" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_fields {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[32],value:crate::codecs::ListContentQueryIncludeFieldsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/42" },e))?});
    }
    if let std::option::Option::Some(value)=&input.exclude_fields {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[33],value:crate::codecs::ListContentQueryExcludeFieldsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/43" },e))?});
    }
    if let std::option::Option::Some(value)=&input.async_augment_metadata {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[34],value:crate::codecs::ListContentQueryAsyncAugmentMetadataCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/44" },e))?});
    }
    if let std::option::Option::Some(value)=&input.async_refresh_local_media_agent {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[35],value:crate::codecs::ListContentQueryAsyncRefreshLocalMediaAgentCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/45" },e))?});
    }
    if let std::option::Option::Some(value)=&input.nocache {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[36],value:crate::codecs::ListContentQueryNocacheCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/46" },e))?});
    }
    if let std::option::Option::Some(value)=&input.skip_refresh {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[37],value:crate::codecs::ListContentQuerySkipRefreshCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/47" },e))?});
    }
    if let std::option::Option::Some(value)=&input.include_optional_elements {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[38],value:crate::codecs::ListContentQueryIncludeOptionalElementsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/48" },e))?});
    }
    if let std::option::Option::Some(value)=&input.exclude_elements {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[39],value:crate::codecs::ListContentQueryExcludeElementsCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/49" },e))?});
    }
    if let std::option::Option::Some(value)=&input.filters {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[40],value:crate::codecs::ListContentQueryFiltersCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/50" },e))?});
    }
    if let std::option::Option::Some(value)=&input.unwatched {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[41],value:crate::codecs::ListContentQueryUnwatchedCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/51" },e))?});
    }
    if let std::option::Option::Some(value)=&input.genre {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[42],value:crate::codecs::ListContentQueryGenreCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/52" },e))?});
    }
    if let std::option::Option::Some(value)=&input.studio {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[43],value:crate::codecs::ListContentQueryStudioCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/53" },e))?});
    }
    if let std::option::Option::Some(value)=&input.content_rating {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[44],value:crate::codecs::ListContentQueryContentRatingCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/54" },e))?});
    }
    if let std::option::Option::Some(value)=&input.resolution {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[45],value:crate::codecs::ListContentQueryResolutionCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/55" },e))?});
    }
    if let std::option::Option::Some(value)=&input.year {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[46],value:crate::codecs::ListContentQueryYearCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/56" },e))?});
    }
    if let std::option::Option::Some(value)=&input.first_character {
    parameters.push(crate::http::ParameterValue{parameter:OPERATION.parameters[47],value:crate::codecs::ListContentQueryFirstCharacterCodec::encode_value(value).map_err(|e|crate::http::request_codec_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/parameters/57" },e))?});
    }
    let body=std::option::Option::None;
    let _=limits;
    let exchange=client.open(&OPERATION,&parameters,body).await?;
    let raw=exchange.read().await?;
    let selected=raw.selection(&OPERATION)?;
    match (selected.response,selected.media,selected.forbidden) {
        (0,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=ListContentStatus200Headers::from_headers(&raw.headers).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200" },e))?;
            let data=crate::codecs::ListContentResponse200Codec::decode_bytes(&raw.body).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/200" },e))?;
            let response=raw.into_typed_response(data,"application/json",typed_headers,OPERATION.responses[0].links);
            {let _=status;std::result::Result::Ok(ListContentSuccess::Status200(response))}
        },
        (1,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response400TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/400" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/400" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/400" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/400" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[1].links);
            {let _=status;std::result::Result::Err(ListContentError::Api(std::boxed::Box::new(ListContentApiError::Status400(response))))}
        },
        (2,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response401TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/401" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/401" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/401" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/401" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[2].links);
            {let _=status;std::result::Result::Err(ListContentError::Api(std::boxed::Box::new(ListContentApiError::Status401(response))))}
        },
        (3,std::option::Option::Some(0),_)=>{
            let status=raw.status;
            let typed_headers=();
            let data=crate::codecs::Response404TextHtmlCodec::decode_value(crate::http::scalar_value(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/404" },std::str::from_utf8(&raw.body).map_err(|_|raw.response_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/404" },crate::http::SdkErrorKind::ResponseDecoding,"text body is not UTF-8"))?,crate::http::ScalarType::String).map_err(|e|raw.wire_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/404" },e))?).map_err(|e|raw.decoding_error(OPERATION.source,crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/paths/~1library~1sections~1{sectionId}~1all/get/responses/404" },e))?;
            let response=raw.into_typed_response(data,"text/html",typed_headers,OPERATION.responses[3].links);
            {let _=status;std::result::Result::Err(ListContentError::Api(std::boxed::Box::new(ListContentApiError::Status404(response))))}
        },
        _=>std::result::Result::Err(raw.unexpected_error(OPERATION.source,OPERATION.source).into()),
    }
}
#[cfg(feature="reqwest-rustls")]
#[doc="# Native first request\n\n```no_run\nuse plex_api::{Client,Credentials};\nuse plex_api::operations::list_content as operation;\n\npub async fn first_request(api_key: String, parameter_section_id: plex_api::models::ListContentPathSectionId)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let input=operation::ListContent::new(parameter_section_id);\n    let response=client.list_content(input).await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod quickstart {}
