# plex-api: every operation

## Activities

- `list_activities`: `GET /activities` Get all activities.
- `cancel_activity`: `DELETE /activities/{activityId}` Cancel a running activity. Needs `activity_id`.

## Authentication

- `register_device_jwk`: `POST /auth/jwk` Register Device JWK.
- `get_auth_keys`: `GET /auth/keys` Get Auth Keys.
- `get_auth_nonce`: `GET /auth/nonce` Get Auth Nonce.
- `exchange_jwt_token`: `POST /auth/token` Exchange JWT Token.
- `get_claim_token`: `GET /claim/token.json` Get Claim Token.
- `get_features`: `GET /features` Get Features.
- `switch_home_user`: `POST /home/users/{id}/switch` Switch Home User. Needs `id`.
- `ping`: `GET /ping` Ping the server.
- `create_legacy_pin`: `POST /pins.xml` Create Legacy PIN.
- `create_o_auth_pin`: `POST /pins` Create OAuth PIN.
- `link_o_auth_pin`: `PUT /pins/link` Link OAuth PIN.
- `get_o_auth_pin`: `GET /pins/{pinId}` Get OAuth PIN Status. Needs `pin_id`.
- `get_server_access_tokens`: `GET /server/access_tokens` Get Server Access Tokens.
- `get_token_details`: `GET /user` Get Token Details.
- `change_password`: `POST /users/password` Change Password.
- `post_users_sign_in_data`: `POST /users/signin` Get User Sign In Data.
- `sign_out`: `DELETE /users/signout` Sign Out.

## Butler

- `stop_tasks`: `DELETE /butler` Stop all Butler tasks.
- `get_tasks`: `GET /butler` Get all Butler tasks.
- `start_tasks`: `POST /butler` Start all Butler tasks.
- `stop_task`: `DELETE /butler/{butlerTask}` Stop a single Butler task. Needs `butler_task`.
- `start_task`: `POST /butler/{butlerTask}` Start a single Butler task. Needs `butler_task`.

## Collections

- `create_collection`: `POST /library/collections` Create collection. Needs `section_id`.

## Content

- `get_collection_image`: `GET /library/collections/{collectionId}/composite/{updatedAt}` Get a collection's image. Needs `collection_id`, `updated_at`.
- `get_collection_items`: `GET /library/collections/{collectionId}/items` Get items in a collection. Needs `collection_id`.
- `get_metadata_item`: `GET /library/metadata/{ids}` Get a metadata item. Needs `ids`.
- `get_albums`: `GET /library/sections/{sectionId}/albums` Set section albums. Needs `section_id`.
- `list_content`: `GET /library/sections/{sectionId}/all` Get items in the section. Needs `section_id`.
- `get_all_leaves`: `GET /library/sections/{sectionId}/allLeaves` Set section leaves. Needs `section_id`.
- `get_arts`: `GET /library/sections/{sectionId}/arts` Set section artwork. Needs `section_id`.
- `get_categories`: `GET /library/sections/{sectionId}/categories` Set section categories. Needs `section_id`.
- `get_cluster`: `GET /library/sections/{sectionId}/cluster` Set section clusters. Needs `section_id`.
- `get_sonic_path`: `GET /library/sections/{sectionId}/computePath` Similar tracks to transition from one to another. Needs `section_id`, `start_id`, `end_id`.
- `get_folders`: `GET /library/sections/{sectionId}/location` Get all folder locations. Needs `section_id`.
- `list_moments`: `GET /library/sections/{sectionId}/moment` Set section moments. Needs `section_id`.
- `get_sonically_similar`: `GET /library/sections/{sectionId}/nearest` The nearest audio tracks. Needs `section_id`, `values`.

## DVRs

- `list_dv_rs`: `GET /livetv/dvrs` Get DVRs.
- `create_dvr`: `POST /livetv/dvrs` Create a DVR.
- `delete_dvr`: `DELETE /livetv/dvrs/{dvrId}` Delete a single DVR. Needs `dvr_id`.
- `get_dvr`: `GET /livetv/dvrs/{dvrId}` Get a single DVR. Needs `dvr_id`.
- `patch_dvr_settings`: `PATCH /livetv/dvrs/{dvrId}` Update DVR Settings. Needs `dvr_id`.
- `update_dvr_settings`: `PUT /livetv/dvrs/{dvrId}` Update DVR Settings. Needs `dvr_id`.
- `get_dvr_channels`: `GET /livetv/dvrs/{dvrId}/channels` Get DVR Channels. Needs `dvr_id`.
- `tune_channel`: `POST /livetv/dvrs/{dvrId}/channels/{channel}/tune` Tune a channel on a DVR. Needs `dvr_id`, `channel`.
- `remove_device_from_dvr`: `DELETE /livetv/dvrs/{dvrId}/devices/{deviceId}` Remove a device from an existing DVR. Needs `dvr_id`, `device_id`.
- `add_device_to_dvr`: `PUT /livetv/dvrs/{dvrId}/devices/{deviceId}` Add a device to an existing DVR. Needs `dvr_id`, `device_id`.
- `get_dvr_guide`: `GET /livetv/dvrs/{dvrId}/guide` Get DVR Guide. Needs `dvr_id`.
- `delete_lineup`: `DELETE /livetv/dvrs/{dvrId}/lineups` Delete a DVR Lineup. Needs `dvr_id`, `lineup`.
- `add_lineup`: `PUT /livetv/dvrs/{dvrId}/lineups` Add a DVR Lineup. Needs `dvr_id`, `lineup`.
- `set_dvr_preferences`: `PUT /livetv/dvrs/{dvrId}/prefs` Set DVR preferences. Needs `dvr_id`.
- `stop_dvr_reload`: `DELETE /livetv/dvrs/{dvrId}/reloadGuide` Tell a DVR to stop reloading program guide. Needs `dvr_id`.
- `reload_guide`: `POST /livetv/dvrs/{dvrId}/reloadGuide` Tell a DVR to reload program guide. Needs `dvr_id`.

## Devices

- `get_available_grabbers`: `GET /media/grabbers` Get available grabbers.
- `list_devices`: `GET /media/grabbers/devices` Get all devices.
- `add_device`: `POST /media/grabbers/devices` Add a device.
- `discover_devices`: `GET /media/grabbers/devices/discover` Tell grabbers to discover devices.
- `remove_device`: `DELETE /media/grabbers/devices/{deviceId}` Remove a device. Needs `device_id`.
- `get_device_details`: `GET /media/grabbers/devices/{deviceId}` Get device details. Needs `device_id`.
- `modify_device`: `PUT /media/grabbers/devices/{deviceId}` Enable or disable a device. Needs `device_id`.
- `set_channelmap`: `PUT /media/grabbers/devices/{deviceId}/channelmap` Set a device's channel mapping. Needs `device_id`.
- `get_devices_channels`: `GET /media/grabbers/devices/{deviceId}/channels` Get a device's channels. Needs `device_id`.
- `set_device_preferences`: `PUT /media/grabbers/devices/{deviceId}/prefs` Set device preferences. Needs `device_id`.
- `stop_scan`: `DELETE /media/grabbers/devices/{deviceId}/scan` Tell a device to stop scanning for channels. Needs `device_id`.
- `scan`: `POST /media/grabbers/devices/{deviceId}/scan` Tell a device to scan for channels. Needs `device_id`.
- `get_thumb`: `GET /media/grabbers/devices/{deviceId}/thumb/{version}` Get device thumb. Needs `device_id`, `version`.

## Download Queue

- `create_download_queue`: `POST /downloadQueue` Create download queue.
- `get_download_queue`: `GET /downloadQueue/{queueId}` Get a download queue. Needs `queue_id`.
- `add_download_queue_items`: `POST /downloadQueue/{queueId}/add` Add to download queue. Needs `queue_id`, `keys`.
- `list_download_queue_items`: `GET /downloadQueue/{queueId}/items` Get download queue items. Needs `queue_id`.
- `remove_download_queue_items`: `DELETE /downloadQueue/{queueId}/items/{itemId}` Delete download queue items. Needs `queue_id`, `item_id`.
- `get_download_queue_items`: `GET /downloadQueue/{queueId}/items/{itemId}` Get download queue items. Needs `queue_id`, `item_id`.
- `restart_processing_download_queue_items`: `POST /downloadQueue/{queueId}/items/{itemId}/restart` Restart processing of items from the decision. Needs `queue_id`, `item_id`.
- `get_item_decision`: `GET /downloadQueue/{queueId}/item/{itemId}/decision` Grab download queue item decision. Needs `queue_id`, `item_id`.
- `get_download_queue_media`: `GET /downloadQueue/{queueId}/item/{itemId}/media` Grab download queue media. Needs `queue_id`, `item_id`.

## EPG

- `compute_channel_map`: `GET /livetv/epg/channelmap` Compute the best channel map. Needs `device`, `lineup`.
- `get_channels`: `GET /livetv/epg/channels` Get channels for a lineup. Needs `lineup`.
- `get_countries`: `GET /livetv/epg/countries` Get all countries.
- `get_countries_lineups`: `GET /livetv/epg/countries/{country}/{epgId}/lineups` Get lineups for a country via postal code. Needs `country`, `epg_id`.
- `get_country_regions`: `GET /livetv/epg/countries/{country}/{epgId}/regions` Get regions for a country. Needs `country`, `epg_id`.
- `list_lineups`: `GET /livetv/epg/countries/{country}/{epgId}/regions/{region}/lineups` Get lineups for a region. Needs `country`, `epg_id`, `region`.
- `get_all_languages`: `GET /livetv/epg/languages` Get all languages.
- `get_lineup`: `GET /livetv/epg/lineup` Compute the best lineup. Needs `device`, `lineup_group`.
- `get_lineup_channels`: `GET /livetv/epg/lineupchannels` Get the channels for multiple lineups. Needs `lineup`.

## Events

- `get_notifications`: `GET /:/eventsource/notifications` Connect to Eventsource.
- `connect_web_socket`: `GET /:/websockets/notifications` Connect to WebSocket.

## General

- `get_server_info`: `GET /` Get PMS info.
- `get_system_accounts`: `GET /accounts` Get System Accounts.
- `get_user_webhooks`: `GET /api/v2/user/webhooks` User Webhooks.
- `add_user_webhook`: `POST /api/v2/user/webhooks` Add User Webhook.
- `get_clients`: `GET /clients` Get Clients.
- `get_cloud_server`: `GET /cloud_server` Get Cloud Server.
- `get_system_devices`: `GET /devices` Get System Devices.
- `download_database_diagnostics`: `GET /diagnostics/databases` Download Database Diagnostics.
- `download_log_bundle`: `GET /diagnostics/logs` Download Log Bundle.
- `get_plex_downloads`: `GET /downloads/{channel}.json` Get Plex Downloads. Needs `channel`.
- `get_geo_ip`: `GET /geoip` Get GeoIP.
- `get_identity`: `GET /identity` Get PMS identity.
- `get_ip`: `GET /ip` Get IP.
- `claim_server`: `POST /myplex/claim` Claim Server.
- `refresh_reachability`: `PUT /myplex/refreshReachability` Refresh Reachability.
- `get_source_connection_information`: `GET /security/resources` Get Source Connection Information. Needs `source`.
- `create_transient_token`: `POST /security/token` Get Transient Tokens. Needs `type_`, `scope`.
- `get_local_servers`: `GET /servers` Get Local Servers.
- `browse_filesystem`: `GET /services/browse` Browse Filesystem.
- `browse_filesystem_path`: `GET /services/browse/{base64path}` Browse Filesystem Path. Needs `base64path`, `include_files`.
- `get_bandwidth_statistics`: `GET /statistics/bandwidth` Get Bandwidth Statistics.
- `get_resource_statistics`: `GET /statistics/resources` Get Resource Statistics.
- `get_metadata_agents`: `GET /system/agents` Get Metadata Agents.
- `get_webhooks`: `GET /webhooks` Get Webhooks.
- `add_webhook`: `POST /webhooks` Add Webhook.

## Hubs

- `get_all_hubs`: `GET /hubs` Get global hubs.
- `get_continue_watching`: `GET /hubs/continueWatching` Get the continue watching hub.
- `get_continue_watching_items`: `GET /hubs/continueWatching/items` Get Continue Watching Items.
- `get_home_recently_added`: `GET /hubs/home/recentlyAdded` Get home hubs Recently Added.
- `get_hub_items`: `GET /hubs/items` Get a hub's items. Needs `identifier`.
- `get_metadata_hubs`: `GET /hubs/metadata/{metadataId}` Get hubs for section by metadata item. Needs `metadata_id`.
- `get_postplay_hubs`: `GET /hubs/metadata/{metadataId}/postplay` Get postplay hubs. Needs `metadata_id`.
- `get_related_hubs`: `GET /hubs/metadata/{metadataId}/related` Get related hubs. Needs `metadata_id`.
- `get_promoted_hubs`: `GET /hubs/promoted` Get the hubs which are promoted.
- `get_section_hubs`: `GET /hubs/sections/{sectionId}` Get section hubs. Needs `section_id`.
- `reset_section_defaults`: `DELETE /hubs/sections/{sectionId}/manage` Reset hubs to defaults. Needs `section_id`.
- `list_hubs`: `GET /hubs/sections/{sectionId}/manage` Get hubs. Needs `section_id`.
- `create_custom_hub`: `POST /hubs/sections/{sectionId}/manage` Create a custom hub. Needs `section_id`, `metadata_item_id`.
- `move_hub`: `PUT /hubs/sections/{sectionId}/manage/move` Move Hub. Needs `section_id`, `identifier`.
- `delete_custom_hub`: `DELETE /hubs/sections/{sectionId}/manage/{identifier}` Delete a custom hub. Needs `section_id`, `identifier`.
- `update_hub_visibility`: `PUT /hubs/sections/{sectionId}/manage/{identifier}` Change hub visibility. Needs `section_id`, `identifier`.

## Library

- `get_root_library`: `GET /library` Get Root Library.
- `get_library_items`: `GET /library/all` Get all items in library.
- `delete_caches`: `DELETE /library/caches` Delete library caches.
- `clean_bundles`: `PUT /library/clean/bundles` Clean bundles.
- `ingest_transient_item`: `POST /library/file` Ingest a transient item.
- `get_library_matches`: `GET /library/matches` Get library matches. Needs `type_`.
- `get_chapter_image`: `GET /library/media/{mediaId}/chapterImages/{chapter}` Get a chapter image. Needs `media_id`, `chapter`.
- `get_augmentation_status`: `GET /library/metadata/augmentations/{augmentationId}` Get augmentation status. Needs `augmentation_id`.
- `delete_metadata_item`: `DELETE /library/metadata/{ids}` Delete a metadata item. Needs `ids`.
- `edit_metadata_item`: `PUT /library/metadata/{ids}` Edit a metadata item. Needs `ids`.
- `detect_ads`: `PUT /library/metadata/{ids}/addetect` Ad-detect an item. Needs `ids`.
- `get_all_item_leaves`: `GET /library/metadata/{ids}/allLeaves` Get the leaves of an item. Needs `ids`.
- `analyze_metadata`: `PUT /library/metadata/{ids}/analyze` Analyze an item. Needs `ids`.
- `generate_thumbs`: `PUT /library/metadata/{ids}/chapterThumbs` Generate thumbs of chapters for an item. Needs `ids`.
- `detect_credits`: `PUT /library/metadata/{ids}/credits` Credit detect a metadata item. Needs `ids`.
- `get_extras`: `GET /library/metadata/{ids}/extras` Get an item's extras. Needs `ids`.
- `add_extras`: `POST /library/metadata/{ids}/extras` Add to an item's extras. Needs `ids`, `url`.
- `get_file`: `GET /library/metadata/{ids}/file` Get a file from a metadata or media bundle. Needs `ids`.
- `start_bif_generation`: `PUT /library/metadata/{ids}/index` Start BIF generation of an item. Needs `ids`.
- `detect_intros`: `PUT /library/metadata/{ids}/intro` Intro detect an item. Needs `ids`.
- `create_marker`: `POST /library/metadata/{ids}/marker` Create a marker. Needs `ids`, `type_`, `start_time_offset`.
- `delete_marker`: `DELETE /library/metadata/{ids}/marker/{marker}` Delete a marker. Needs `ids`, `marker`.
- `edit_marker`: `PUT /library/metadata/{ids}/marker/{marker}` Edit a marker. Needs `ids`, `marker`, `type_`, `start_time_offset`.
- `match_item`: `PUT /library/metadata/{ids}/match` Match a metadata item. Needs `ids`.
- `list_matches`: `PUT /library/metadata/{ids}/matches` Get metadata matches for an item. Needs `ids`.
- `delete_media_item`: `DELETE /library/metadata/{ids}/media/{mediaItem}` Delete a media item. Needs `ids`, `media_item`.
- `merge_items`: `PUT /library/metadata/{ids}/merge` Merge a metadata item. Needs `ids`.
- `set_item_preferences`: `PUT /library/metadata/{ids}/prefs` Set metadata preferences. Needs `ids`.
- `refresh_items_metadata`: `PUT /library/metadata/{ids}/refresh` Refresh a metadata item. Needs `ids`.
- `get_related_items`: `GET /library/metadata/{ids}/related` Get related items. Needs `ids`.
- `list_similar`: `GET /library/metadata/{ids}/similar` Get similar items. Needs `ids`.
- `split_item`: `PUT /library/metadata/{ids}/split` Split a metadata item. Needs `ids`.
- `get_subtitles`: `GET /library/metadata/{ids}/subtitles` Get subtitles. Needs `ids`.
- `get_item_tree`: `GET /library/metadata/{ids}/tree` Get metadata items as a tree. Needs `ids`.
- `unmatch`: `PUT /library/metadata/{ids}/unmatch` Unmatch a metadata item. Needs `ids`.
- `list_top_users`: `GET /library/metadata/{ids}/users/top` Get metadata top users. Needs `ids`.
- `detect_voice_activity`: `PUT /library/metadata/{ids}/voiceActivity` Detect voice activity. Needs `ids`.
- `set_item_artwork`: `POST /library/metadata/{ids}/{element}` Set an item's artwork, theme, etc. Needs `ids`, `element`.
- `update_item_artwork`: `PUT /library/metadata/{ids}/{element}` Set an item's artwork, theme, etc. Needs `ids`, `element`.
- `get_item_artwork`: `GET /library/metadata/{ids}/{element}/{timestamp}` Get an item's artwork, theme, etc. Needs `ids`, `element`, `timestamp`.
- `upload_art`: `POST /library/metadata/{id}/arts` Upload media art Art. Needs `id`.
- `get_metadata_children`: `GET /library/metadata/{id}/children` Get Metadata Children. Needs `id`.
- `get_metadata_grandchildren`: `GET /library/metadata/{id}/grandchildren` Get Metadata Grandchildren. Needs `id`.
- `get_nearest_metadata`: `GET /library/metadata/{id}/nearest` Get Nearest Metadata. Needs `id`.
- `upload_poster`: `POST /library/metadata/{id}/posters` Upload media art Poster. Needs `id`.
- `optimize_database`: `PUT /library/optimize` Optimize the Database.
- `set_stream_selection`: `PUT /library/parts/{partId}` Set stream selection. Needs `part_id`.
- `get_part_index`: `GET /library/parts/{partId}/indexes/{index}` Get BIF index for a part. Needs `part_id`, `index`.
- `get_image_from_bif`: `GET /library/parts/{partId}/indexes/{index}/{offset}` Get an image from part BIF. Needs `part_id`, `index`, `offset`.
- `get_media_part`: `GET /library/parts/{partId}/{changestamp}/{filename}` Get a media part. Needs `part_id`, `changestamp`, `filename`.
- `get_person`: `GET /library/people/{personId}` Get person details. Needs `person_id`.
- `list_person_media`: `GET /library/people/{personId}/media` Get media for a person. Needs `person_id`.
- `get_random_artwork`: `GET /library/randomArtwork` Get random artwork.
- `get_recently_added_global`: `GET /library/recentlyAdded` Get Global Recently Added.
- `get_library_sections_fallback`: `GET /library/sections` List library sections.
- `add_section`: `POST /library/sections` Add a library section. Needs `name`, `type_`, `agent`, `language`, `location`.
- `get_sections`: `GET /library/sections/all` Get library sections (main Media Provider Only).
- `stop_all_refreshes`: `DELETE /library/sections/all/refresh` Stop refresh.
- `get_sections_prefs`: `GET /library/sections/prefs` Get section prefs. Needs `type_`.
- `refresh_sections_metadata`: `POST /library/sections/refresh` Refresh all sections.
- `delete_library_section`: `DELETE /library/sections/{sectionId}` Delete a library section. Needs `section_id`.
- `get_library_details`: `GET /library/sections/{sectionId}` Get a library section by id. Needs `section_id`.
- `edit_section`: `PUT /library/sections/{sectionId}` Edit a library section. Needs `section_id`, `agent`.
- `update_items`: `PUT /library/sections/{sectionId}/all` Set the fields of the filtered items. Needs `section_id`.
- `start_analysis`: `PUT /library/sections/{sectionId}/analyze` Analyze a section. Needs `section_id`.
- `autocomplete`: `GET /library/sections/{sectionId}/autocomplete` Get autocompletions for search. Needs `section_id`.
- `get_collections`: `GET /library/sections/{sectionId}/collections` Get collections in a section. Needs `section_id`.
- `delete_collection`: `DELETE /library/sections/{sectionId}/collection/{collectionId}` Delete a collection. Needs `section_id`, `collection_id`.
- `get_common`: `GET /library/sections/{sectionId}/common` Get common fields for items. Needs `section_id`.
- `get_section_image`: `GET /library/sections/{sectionId}/composite/{updatedAt}` Get a section composite image. Needs `section_id`, `updated_at`.
- `get_by_content_rating`: `GET /library/sections/{sectionId}/contentRating` Get By Content Rating. Needs `section_id`.
- `get_by_decade`: `GET /library/sections/{sectionId}/decade` Get By Decade. Needs `section_id`.
- `empty_trash_put`: `PUT /library/sections/{sectionId}/emptyTrash` Empty section trash. Needs `section_id`.
- `get_section_filters`: `GET /library/sections/{sectionId}/filters` Get section filters. Needs `section_id`.
- `get_first_characters`: `GET /library/sections/{sectionId}/firstCharacter` Get list of first characters. Needs `section_id`.
- `get_section_folder`: `GET /library/sections/{sectionId}/folder` Get library folder contents. Needs `section_id`.
- `delete_indexes`: `DELETE /library/sections/{sectionId}/indexes` Delete section indexes. Needs `section_id`.
- `delete_intros`: `DELETE /library/sections/{sectionId}/intros` Delete section intro markers. Needs `section_id`.
- `get_section_labels`: `GET /library/sections/{sectionId}/label` Get Section Labels. Needs `section_id`.
- `get_newest_for_section`: `GET /library/sections/{sectionId}/newest` Get Newest for Section. Needs `section_id`.
- `get_on_deck_for_section`: `GET /library/sections/{sectionId}/onDeck` Get On Deck for Section. Needs `section_id`.
- `get_section_preferences`: `GET /library/sections/{sectionId}/prefs` Get section prefs. Needs `section_id`.
- `set_section_preferences`: `PUT /library/sections/{sectionId}/prefs` Set section prefs. Needs `section_id`, `prefs`.
- `get_recently_added_for_section`: `GET /library/sections/{sectionId}/recentlyAdded` Get Recently Added for Section. Needs `section_id`.
- `cancel_refresh`: `DELETE /library/sections/{sectionId}/refresh` Cancel section refresh. Needs `section_id`.
- `refresh_section`: `GET /library/sections/{sectionId}/refresh` Get Refresh Section. Needs `section_id`.
- `refresh_section_post`: `POST /library/sections/{sectionId}/refresh` Refresh Section. Needs `section_id`.
- `get_by_resolution`: `GET /library/sections/{sectionId}/resolution` Get By Resolution. Needs `section_id`.
- `search_section`: `GET /library/sections/{sectionId}/search` Search Section. Needs `section_id`, `type_`.
- `get_available_sorts`: `GET /library/sections/{sectionId}/sorts` Get a section sorts. Needs `section_id`.
- `get_section_timeline`: `GET /library/sections/{sectionId}/timeline` Get Section Timeline. Needs `section_id`.
- `get_unwatched_for_section`: `GET /library/sections/{sectionId}/unwatched` Get Unwatched for Section. Needs `section_id`.
- `get_by_year`: `GET /library/sections/{sectionId}/year` Get By Year. Needs `section_id`.
- `delete_stream`: `DELETE /library/streams/{streamId}.{ext}` Delete a stream. Needs `stream_id`, `ext`.
- `get_stream`: `GET /library/streams/{streamId}.{ext}` Get a stream. Needs `stream_id`, `ext`.
- `set_stream_offset`: `PUT /library/streams/{streamId}.{ext}` Set a stream offset. Needs `stream_id`, `ext`.
- `get_stream_levels`: `GET /library/streams/{streamId}/levels` Get loudness about a stream in json. Needs `stream_id`.
- `get_stream_loudness`: `GET /library/streams/{streamId}/loudness` Get loudness about a stream. Needs `stream_id`.
- `get_tags`: `GET /library/tags` Get all library tags of a type. Needs `type_`.

## Library Collections

- `add_collection_items`: `PUT /library/collections/{collectionId}/items` Add items to a collection. Needs `collection_id`, `uri`.
- `update_collection_item`: `PUT /library/collections/{collectionId}/items/{itemId}` Update an item in a collection. Needs `collection_id`, `item_id`.
- `move_collection_item`: `PUT /library/collections/{collectionId}/items/{itemId}/move` Reorder an item in the collection. Needs `collection_id`, `item_id`.

## Library Playlists

- `create_playlist`: `POST /playlists` Create a Playlist.
- `upload_playlist`: `POST /playlists/upload` Upload media art.
- `delete_playlist`: `DELETE /playlists/{playlistId}` Delete a Playlist. Needs `playlist_id`.
- `update_playlist`: `PUT /playlists/{playlistId}` Editing a Playlist. Needs `playlist_id`.
- `get_playlist_generators`: `GET /playlists/{playlistId}/generators` Get a playlist's generators. Needs `playlist_id`.
- `clear_playlist_items`: `DELETE /playlists/{playlistId}/items` Clearing a playlist. Needs `playlist_id`.
- `add_playlist_items`: `PUT /playlists/{playlistId}/items` Adding to a Playlist. Needs `playlist_id`.
- `delete_playlist_item`: `DELETE /playlists/{playlistId}/items/{generatorId}` Delete a Generator. Needs `playlist_id`, `generator_id`.
- `get_playlist_generator`: `GET /playlists/{playlistId}/items/{generatorId}` Get a playlist generator. Needs `playlist_id`, `generator_id`.
- `modify_playlist_generator`: `PUT /playlists/{playlistId}/items/{generatorId}` Modify a Generator. Needs `playlist_id`, `generator_id`.
- `get_playlist_generator_items`: `GET /playlists/{playlistId}/items/{generatorId}/items` Get a playlist generator's items. Needs `playlist_id`, `generator_id`.
- `refresh_playlist`: `PUT /playlists/{playlistId}/items/{generatorId}/{metadataId}/{action}` Reprocess a generator. Needs `playlist_id`, `generator_id`, `metadata_id`, `action`.
- `move_playlist_item`: `PUT /playlists/{playlistId}/items/{playlistItemId}/move` Moving items in a playlist. Needs `playlist_id`, `playlist_item_id`.

## Live TV

- `get_dvr_recordings_by_dvr`: `GET /livetv/dvrs/{dvrId}/recordings` Get DVR Recordings by DVR. Needs `dvr_id`.
- `get_sessions`: `GET /livetv/sessions` Get all sessions.
- `delete_live_tv_session`: `DELETE /livetv/sessions/{sessionId}` Delete Live TV Session. Needs `session_id`.
- `get_live_tv_session`: `GET /livetv/sessions/{sessionId}` Get a single session. Needs `session_id`.
- `get_session_playlist_index`: `GET /livetv/sessions/{sessionId}/{consumerId}/index.m3u8` Get a session playlist index. Needs `session_id`, `consumer_id`.
- `get_session_segment`: `GET /livetv/sessions/{sessionId}/{consumerId}/{segmentId}` Get a single session segment. Needs `session_id`, `consumer_id`, `segment_id`.

## Log

- `write_log`: `POST /log` Logging a multi-line message to the Plex Media Server log. Needs `body`.
- `write_message`: `PUT /log` Logging a single-line message to the Plex Media Server log.
- `enable_papertrail`: `POST /log/networked` Enabling Papertrail.

## Play Queue

- `create_play_queue`: `POST /playQueues` Create a play queue. Needs `type_`.
- `get_play_queue`: `GET /playQueues/{playQueueId}` Retrieve a play queue. Needs `play_queue_id`.
- `add_to_play_queue`: `PUT /playQueues/{playQueueId}` Add a generator or playlist to a play queue. Needs `play_queue_id`.
- `clear_play_queue`: `DELETE /playQueues/{playQueueId}/items` Clear a play queue. Needs `play_queue_id`.
- `delete_play_queue_item`: `DELETE /playQueues/{playQueueId}/items/{playQueueItemId}` Delete an item from a play queue. Needs `play_queue_id`, `play_queue_item_id`.
- `move_play_queue_item`: `PUT /playQueues/{playQueueId}/items/{playQueueItemId}/move` Move an item in a play queue. Needs `play_queue_id`, `play_queue_item_id`.
- `reset_play_queue`: `PUT /playQueues/{playQueueId}/reset` Reset a play queue. Needs `play_queue_id`.
- `shuffle`: `PUT /playQueues/{playQueueId}/shuffle` Shuffle a play queue. Needs `play_queue_id`.
- `unshuffle`: `PUT /playQueues/{playQueueId}/unshuffle` Unshuffle a play queue. Needs `play_queue_id`.

## Playback

- `get_progress`: `GET /:/progress` Get Progress. Needs `key`, `time`.
- `remove_from_continue_watching`: `PUT /actions/removeFromContinueWatching` Remove From Continue Watching. Needs `key`.
- `player_audio_stream`: `POST /player/playback/audioStream` Player Audio Stream.
- `player_mute`: `POST /player/playback/mute` Player Mute.
- `player_pause`: `POST /player/playback/pause` Player Pause.
- `player_play`: `POST /player/playback/play` Player Play.
- `player_play_media`: `POST /player/playback/playMedia` Player Play Media.
- `player_refreshplayqueue`: `POST /player/playback/refreshPlayQueue` Player Refresh Play Queue.
- `player_seek`: `POST /player/playback/seek` Player Seek.
- `player_set_parameters`: `POST /player/playback/setParameters` Player Set Parameters.
- `player_set_rating`: `POST /player/playback/setRating` Player Set Rating.
- `player_set_state`: `POST /player/playback/setState` Player Set State.
- `player_set_streams`: `POST /player/playback/setStreams` Player Set Streams.
- `player_set_text_stream`: `POST /player/playback/setTextStream` Player Set Text Stream.
- `player_set_view_offset`: `POST /player/playback/setViewOffset` Player Set View Offset.
- `player_skip_by`: `POST /player/playback/skipBy` Player Skip By.
- `player_skip_to`: `POST /player/playback/skipTo` Player Skip To.
- `player_stepback`: `POST /player/playback/stepBack` Player Step Back.
- `player_stepforward`: `POST /player/playback/stepForward` Player Step Forward.
- `player_stop`: `POST /player/playback/stop` Player Stop.
- `player_subtitle_stream`: `POST /player/playback/subtitleStream` Player Subtitle Stream.
- `player_unmute`: `POST /player/playback/unmute` Player Unmute.
- `player_video_stream`: `POST /player/playback/videoStream` Player Video Stream.
- `player_volume`: `POST /player/playback/volume` Player Volume.
- `get_client_resources`: `GET /player/resources` Get Client Resources.
- `player_poll_timeline`: `GET /player/timeline/poll` Player Poll Timeline.

## Playlist

- `list_playlists`: `GET /playlists` List playlists.
- `get_playlist`: `GET /playlists/{playlistId}` Retrieve Playlist. Needs `playlist_id`.
- `get_playlist_items`: `GET /playlists/{playlistId}/items` Retrieve Playlist Contents. Needs `playlist_id`.

## Plex

- `get_server_resources`: `GET /resources` Get Server Resources.

## Preferences

- `get_all_preferences`: `GET /:/prefs` Get all preferences.
- `set_preferences`: `PUT /:/prefs` Set preferences. Needs `prefs`.
- `get_preference`: `GET /:/prefs/get` Get a preferences. Needs `id`.

## Provider

- `add_to_watchlist`: `POST /actions/addToWatchlist` Add to Watchlist. Needs `uri`.
- `remove_from_watchlist`: `POST /actions/removeFromWatchlist` Remove from Watchlist. Needs `uri`.
- `search_discover`: `GET /library/search` Search Discover.
- `get_watchlist`: `GET /library/sections/watchlist/all` Get Watchlist.
- `list_providers`: `GET /media/providers` Get the list of available media providers.
- `add_provider`: `POST /media/providers` Add a media provider. Needs `url`.
- `refresh_providers`: `POST /media/providers/refresh` Refresh media providers.
- `delete_media_provider`: `DELETE /media/providers/{provider}` Delete a media provider. Needs `provider`.

## Rate

- `set_rating`: `PUT /:/rate` Rate an item. Needs `identifier`, `key`, `rating`.

## Search

- `search_hubs`: `GET /hubs/search` Search Hub. Needs `query`.
- `voice_search_hubs`: `GET /hubs/search/voice` Voice Search Hub. Needs `query`.

## Status

- `list_sessions`: `GET /status/sessions` List Sessions.
- `get_background_tasks`: `GET /status/sessions/background` Get background tasks.
- `list_playback_history`: `GET /status/sessions/history/all` List Playback History.
- `delete_history`: `DELETE /status/sessions/history/{historyId}` Delete Single History Item. Needs `history_id`.
- `get_history_item`: `GET /status/sessions/history/{historyId}` Get Single History Item. Needs `history_id`.
- `terminate_session`: `POST /status/sessions/terminate` Terminate a session. Needs `session_id`.

## Subscriptions

- `cancel_grab`: `DELETE /media/grabbers/operations/{operationId}` Cancel an existing grab. Needs `operation_id`.
- `get_all_subscriptions`: `GET /media/subscriptions` Get all subscriptions.
- `create_subscription`: `POST /media/subscriptions` Create a subscription.
- `process_subscriptions`: `POST /media/subscriptions/process` Process all subscriptions.
- `get_scheduled_recordings`: `GET /media/subscriptions/scheduled` Get all scheduled recordings.
- `get_template`: `GET /media/subscriptions/template` Get the subscription template.
- `delete_subscription`: `DELETE /media/subscriptions/{subscriptionId}` Delete a subscription. Needs `subscription_id`.
- `get_subscription`: `GET /media/subscriptions/{subscriptionId}` Get a single subscription. Needs `subscription_id`.
- `edit_subscription_preferences`: `PUT /media/subscriptions/{subscriptionId}` Edit a subscription. Needs `subscription_id`.
- `reorder_subscription`: `PUT /media/subscriptions/{subscriptionId}/move` Re-order a subscription. Needs `subscription_id`.

## Timeline

- `mark_played`: `PUT /:/scrobble` Mark an item as played. Needs `identifier`, `uri`.
- `report`: `POST /:/timeline` Report media timeline.
- `unscrobble`: `PUT /:/unscrobble` Mark an item as unplayed. Needs `identifier`, `uri`.
- `get_conversion_queue`: `GET /playQueues/1` Get Conversion Queue.

## Transcoder

- `transcode_image`: `GET /photo/:/transcode` Transcode an image.
- `get_transcode_sessions`: `GET /transcode/sessions` Get Transcode Sessions.
- `make_decision`: `GET /{transcodeType}/:/transcode/universal/decision` Make a decision on media playback. Needs `transcode_type`.
- `trigger_fallback`: `POST /{transcodeType}/:/transcode/universal/fallback` Manually trigger a transcoder fallback. Needs `transcode_type`.
- `get_dash_segment`: `GET /{transcodeType}/:/transcode/universal/session/{sessionId}/{segmentId}.m4s` Get DASH Segment. Needs `transcode_type`, `session_id`, `segment_id`.
- `get_hls_segment`: `GET /{transcodeType}/:/transcode/universal/session/{sessionId}/{segmentId}.ts` Get HLS Segment. Needs `transcode_type`, `session_id`, `segment_id`.
- `start_transcode_session`: `GET /{transcodeType}/:/transcode/universal/start.{extension}` Start A Transcoding Session. Needs `transcode_type`, `extension`.
- `transcode_subtitles`: `GET /{transcodeType}/:/transcode/universal/subtitles` Transcode subtitles. Needs `transcode_type`.

## UltraBlur

- `get_colors`: `GET /services/ultrablur/colors` Get UltraBlur Colors. Needs `url`.
- `get_image`: `GET /services/ultrablur/image` Get UltraBlur Image. Needs `top_left`, `top_right`, `bottom_right`, `bottom_left`.

## Updater

- `apply_updates`: `PUT /updater/apply` Applying updates.
- `check_updates`: `PUT /updater/check` Checking for updates.
- `get_updates_status`: `GET /updater/status` Querying status of updates.

## Users

- `accept_invite`: `PUT /api/invites/requests/{inviteId}` Accept an Invite. Needs `invite_id`, `friend`, `home`, `server`.
- `get_legacy_resources`: `GET /api/resources` Get Legacy Resources.
- `get_legacy_users`: `GET /api/users/` Get Legacy Users.
- `get_friends`: `GET /friends` Get Friends.
- `get_home`: `GET /home` Get home hubs.
- `get_home_users`: `GET /home/users` Get home hubs Users.
- `create_home_user`: `POST /home/users` Create Home User.
- `update_restricted_user`: `PUT /home/users/restricted/{userId}` Update Restricted User. Needs `user_id`.
- `delete_home_user`: `DELETE /home/users/{userId}` Delete Home User. Needs `user_id`.
- `update_home_user`: `PUT /home/users/{userId}` Update Home User. Needs `user_id`.
- `get_my_plex_account`: `GET /myplex/account` Get MyPlex Account.
- `get_user_server`: `GET /server` Get User Server Association.
- `get_server_details`: `GET /servers/{machineId}` Get Server Details. Needs `machine_id`.
- `share_server_legacy`: `POST /servers/{machineId}/shared_servers` Share Server (Legacy v1). Needs `machine_id`.
- `get_server_user_features`: `GET /server/users/features` Get Server User Features.
- `share_server`: `POST /shared_servers` Share Server.
- `remove_share`: `DELETE /sharings/{userId}` Remove Share. Needs `user_id`.
- `update_share`: `PUT /sharings/{userId}` Update Share. Needs `user_id`.
- `get_users`: `GET /users` Get list of all connected users.
- `get_account_json`: `GET /users/account.json` Get Account (JSON).
- `get_account_xml`: `GET /users/account` Get Account (XML).
- `update_view_state_sync`: `PUT /user/view_state_sync` Update View State Sync.
- `get_user_opt_outs`: `GET /user/{uuid}/settings/opt_outs` Get User Opt-Outs. Needs `uuid`.
