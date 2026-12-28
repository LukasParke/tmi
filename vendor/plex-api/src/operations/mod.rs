/// GET /. Source operation: getServerInfo.
pub mod get_server_info;
/// GET /:/eventsource/notifications. Source operation: getNotifications.
pub mod get_notifications;
/// GET /:/prefs. Source operation: getAllPreferences.
pub mod get_all_preferences;
/// PUT /:/prefs. Source operation: setPreferences.
pub mod set_preferences;
/// GET /:/prefs/get. Source operation: getPreference.
pub mod get_preference;
/// GET /:/progress. Source operation: getProgress.
pub mod get_progress;
/// PUT /:/rate. Source operation: setRating.
pub mod set_rating;
/// PUT /:/scrobble. Source operation: markPlayed.
pub mod mark_played;
/// POST /:/timeline. Source operation: report.
pub mod report;
/// PUT /:/unscrobble. Source operation: unscrobble.
pub mod unscrobble;
/// GET /:/websockets/notifications. Source operation: connectWebSocket.
pub mod connect_web_socket;
/// GET /accounts. Source operation: getSystemAccounts.
pub mod get_system_accounts;
/// POST /actions/addToWatchlist. Source operation: addToWatchlist.
pub mod add_to_watchlist;
/// PUT /actions/removeFromContinueWatching. Source operation: removeFromContinueWatching.
pub mod remove_from_continue_watching;
/// POST /actions/removeFromWatchlist. Source operation: removeFromWatchlist.
pub mod remove_from_watchlist;
/// GET /activities. Source operation: listActivities.
pub mod list_activities;
/// DELETE /activities/{activityId}. Source operation: cancelActivity.
pub mod cancel_activity;
/// PUT /api/invites/requests/{inviteId}. Source operation: acceptInvite.
pub mod accept_invite;
/// GET /api/resources. Source operation: getLegacyResources.
pub mod get_legacy_resources;
/// GET /api/users/. Source operation: getLegacyUsers.
pub mod get_legacy_users;
/// GET /api/v2/user/webhooks. Source operation: getUserWebhooks.
pub mod get_user_webhooks;
/// POST /api/v2/user/webhooks. Source operation: addUserWebhook.
pub mod add_user_webhook;
/// POST /auth/jwk. Source operation: registerDeviceJWK.
pub mod register_device_jwk;
/// GET /auth/keys. Source operation: getAuthKeys.
pub mod get_auth_keys;
/// GET /auth/nonce. Source operation: getAuthNonce.
pub mod get_auth_nonce;
/// POST /auth/token. Source operation: exchangeJWTToken.
pub mod exchange_jwt_token;
/// DELETE /butler. Source operation: stopTasks.
pub mod stop_tasks;
/// GET /butler. Source operation: getTasks.
pub mod get_tasks;
/// POST /butler. Source operation: startTasks.
pub mod start_tasks;
/// DELETE /butler/{butlerTask}. Source operation: stopTask.
pub mod stop_task;
/// POST /butler/{butlerTask}. Source operation: startTask.
pub mod start_task;
/// GET /claim/token.json. Source operation: getClaimToken.
pub mod get_claim_token;
/// GET /clients. Source operation: getClients.
pub mod get_clients;
/// GET /cloud_server. Source operation: getCloudServer.
pub mod get_cloud_server;
/// GET /devices. Source operation: getSystemDevices.
pub mod get_system_devices;
/// GET /diagnostics/databases. Source operation: downloadDatabaseDiagnostics.
pub mod download_database_diagnostics;
/// GET /diagnostics/logs. Source operation: downloadLogBundle.
pub mod download_log_bundle;
/// POST /downloadQueue. Source operation: createDownloadQueue.
pub mod create_download_queue;
/// GET /downloadQueue/{queueId}. Source operation: getDownloadQueue.
pub mod get_download_queue;
/// POST /downloadQueue/{queueId}/add. Source operation: addDownloadQueueItems.
pub mod add_download_queue_items;
/// GET /downloadQueue/{queueId}/items. Source operation: listDownloadQueueItems.
pub mod list_download_queue_items;
/// DELETE /downloadQueue/{queueId}/items/{itemId}. Source operation: removeDownloadQueueItems.
pub mod remove_download_queue_items;
/// GET /downloadQueue/{queueId}/items/{itemId}. Source operation: getDownloadQueueItems.
pub mod get_download_queue_items;
/// POST /downloadQueue/{queueId}/items/{itemId}/restart. Source operation: restartProcessingDownloadQueueItems.
pub mod restart_processing_download_queue_items;
/// GET /downloadQueue/{queueId}/item/{itemId}/decision. Source operation: getItemDecision.
pub mod get_item_decision;
/// GET /downloadQueue/{queueId}/item/{itemId}/media. Source operation: getDownloadQueueMedia.
pub mod get_download_queue_media;
/// GET /downloads/{channel}.json. Source operation: getPlexDownloads.
pub mod get_plex_downloads;
/// GET /features. Source operation: getFeatures.
pub mod get_features;
/// GET /friends. Source operation: getFriends.
pub mod get_friends;
/// GET /geoip. Source operation: getGeoIP.
pub mod get_geo_ip;
/// GET /home. Source operation: getHome.
pub mod get_home;
/// GET /home/users. Source operation: getHomeUsers.
pub mod get_home_users;
/// POST /home/users. Source operation: createHomeUser.
pub mod create_home_user;
/// PUT /home/users/restricted/{userId}. Source operation: updateRestrictedUser.
pub mod update_restricted_user;
/// POST /home/users/{id}/switch. Source operation: switchHomeUser.
pub mod switch_home_user;
/// DELETE /home/users/{userId}. Source operation: deleteHomeUser.
pub mod delete_home_user;
/// PUT /home/users/{userId}. Source operation: updateHomeUser.
pub mod update_home_user;
/// GET /hubs. Source operation: getAllHubs.
pub mod get_all_hubs;
/// GET /hubs/continueWatching. Source operation: getContinueWatching.
pub mod get_continue_watching;
/// GET /hubs/continueWatching/items. Source operation: getContinueWatchingItems.
pub mod get_continue_watching_items;
/// GET /hubs/home/recentlyAdded. Source operation: getHomeRecentlyAdded.
pub mod get_home_recently_added;
/// GET /hubs/items. Source operation: getHubItems.
pub mod get_hub_items;
/// GET /hubs/metadata/{metadataId}. Source operation: getMetadataHubs.
pub mod get_metadata_hubs;
/// GET /hubs/metadata/{metadataId}/postplay. Source operation: getPostplayHubs.
pub mod get_postplay_hubs;
/// GET /hubs/metadata/{metadataId}/related. Source operation: getRelatedHubs.
pub mod get_related_hubs;
/// GET /hubs/promoted. Source operation: getPromotedHubs.
pub mod get_promoted_hubs;
/// GET /hubs/search. Source operation: searchHubs.
pub mod search_hubs;
/// GET /hubs/search/voice. Source operation: voiceSearchHubs.
pub mod voice_search_hubs;
/// GET /hubs/sections/{sectionId}. Source operation: getSectionHubs.
pub mod get_section_hubs;
/// DELETE /hubs/sections/{sectionId}/manage. Source operation: resetSectionDefaults.
pub mod reset_section_defaults;
/// GET /hubs/sections/{sectionId}/manage. Source operation: listHubs.
pub mod list_hubs;
/// POST /hubs/sections/{sectionId}/manage. Source operation: createCustomHub.
pub mod create_custom_hub;
/// PUT /hubs/sections/{sectionId}/manage/move. Source operation: moveHub.
pub mod move_hub;
/// DELETE /hubs/sections/{sectionId}/manage/{identifier}. Source operation: deleteCustomHub.
pub mod delete_custom_hub;
/// PUT /hubs/sections/{sectionId}/manage/{identifier}. Source operation: updateHubVisibility.
pub mod update_hub_visibility;
/// GET /identity. Source operation: getIdentity.
pub mod get_identity;
/// GET /ip. Source operation: getIP.
pub mod get_ip;
/// GET /library. Source operation: getRootLibrary.
pub mod get_root_library;
/// GET /library/all. Source operation: getLibraryItems.
pub mod get_library_items;
/// DELETE /library/caches. Source operation: deleteCaches.
pub mod delete_caches;
/// PUT /library/clean/bundles. Source operation: cleanBundles.
pub mod clean_bundles;
/// POST /library/collections. Source operation: createCollection.
pub mod create_collection;
/// GET /library/collections/{collectionId}/composite/{updatedAt}. Source operation: getCollectionImage.
pub mod get_collection_image;
/// GET /library/collections/{collectionId}/items. Source operation: getCollectionItems.
pub mod get_collection_items;
/// PUT /library/collections/{collectionId}/items. Source operation: addCollectionItems.
pub mod add_collection_items;
/// PUT /library/collections/{collectionId}/items/{itemId}. Source operation: updateCollectionItem.
pub mod update_collection_item;
/// PUT /library/collections/{collectionId}/items/{itemId}/move. Source operation: moveCollectionItem.
pub mod move_collection_item;
/// POST /library/file. Source operation: ingestTransientItem.
pub mod ingest_transient_item;
/// GET /library/matches. Source operation: getLibraryMatches.
pub mod get_library_matches;
/// GET /library/media/{mediaId}/chapterImages/{chapter}. Source operation: getChapterImage.
pub mod get_chapter_image;
/// GET /library/metadata/augmentations/{augmentationId}. Source operation: getAugmentationStatus.
pub mod get_augmentation_status;
/// DELETE /library/metadata/{ids}. Source operation: deleteMetadataItem.
pub mod delete_metadata_item;
/// GET /library/metadata/{ids}. Source operation: getMetadataItem.
pub mod get_metadata_item;
/// PUT /library/metadata/{ids}. Source operation: editMetadataItem.
pub mod edit_metadata_item;
/// PUT /library/metadata/{ids}/addetect. Source operation: detectAds.
pub mod detect_ads;
/// GET /library/metadata/{ids}/allLeaves. Source operation: getAllItemLeaves.
pub mod get_all_item_leaves;
/// PUT /library/metadata/{ids}/analyze. Source operation: analyzeMetadata.
pub mod analyze_metadata;
/// PUT /library/metadata/{ids}/chapterThumbs. Source operation: generateThumbs.
pub mod generate_thumbs;
/// PUT /library/metadata/{ids}/credits. Source operation: detectCredits.
pub mod detect_credits;
/// GET /library/metadata/{ids}/extras. Source operation: getExtras.
pub mod get_extras;
/// POST /library/metadata/{ids}/extras. Source operation: addExtras.
pub mod add_extras;
/// GET /library/metadata/{ids}/file. Source operation: getFile.
pub mod get_file;
/// PUT /library/metadata/{ids}/index. Source operation: startBifGeneration.
pub mod start_bif_generation;
/// PUT /library/metadata/{ids}/intro. Source operation: detectIntros.
pub mod detect_intros;
/// POST /library/metadata/{ids}/marker. Source operation: createMarker.
pub mod create_marker;
/// DELETE /library/metadata/{ids}/marker/{marker}. Source operation: deleteMarker.
pub mod delete_marker;
/// PUT /library/metadata/{ids}/marker/{marker}. Source operation: editMarker.
pub mod edit_marker;
/// PUT /library/metadata/{ids}/match. Source operation: matchItem.
pub mod match_item;
/// PUT /library/metadata/{ids}/matches. Source operation: listMatches.
pub mod list_matches;
/// DELETE /library/metadata/{ids}/media/{mediaItem}. Source operation: deleteMediaItem.
pub mod delete_media_item;
/// PUT /library/metadata/{ids}/merge. Source operation: mergeItems.
pub mod merge_items;
/// PUT /library/metadata/{ids}/prefs. Source operation: setItemPreferences.
pub mod set_item_preferences;
/// PUT /library/metadata/{ids}/refresh. Source operation: refreshItemsMetadata.
pub mod refresh_items_metadata;
/// GET /library/metadata/{ids}/related. Source operation: getRelatedItems.
pub mod get_related_items;
/// GET /library/metadata/{ids}/similar. Source operation: listSimilar.
pub mod list_similar;
/// PUT /library/metadata/{ids}/split. Source operation: splitItem.
pub mod split_item;
/// GET /library/metadata/{ids}/subtitles. Source operation: getSubtitles.
pub mod get_subtitles;
/// GET /library/metadata/{ids}/tree. Source operation: getItemTree.
pub mod get_item_tree;
/// PUT /library/metadata/{ids}/unmatch. Source operation: unmatch.
pub mod unmatch;
/// GET /library/metadata/{ids}/users/top. Source operation: listTopUsers.
pub mod list_top_users;
/// PUT /library/metadata/{ids}/voiceActivity. Source operation: detectVoiceActivity.
pub mod detect_voice_activity;
/// POST /library/metadata/{ids}/{element}. Source operation: setItemArtwork.
pub mod set_item_artwork;
/// PUT /library/metadata/{ids}/{element}. Source operation: updateItemArtwork.
pub mod update_item_artwork;
/// GET /library/metadata/{ids}/{element}/{timestamp}. Source operation: getItemArtwork.
pub mod get_item_artwork;
/// POST /library/metadata/{id}/arts. Source operation: uploadArt.
pub mod upload_art;
/// GET /library/metadata/{id}/children. Source operation: getMetadataChildren.
pub mod get_metadata_children;
/// GET /library/metadata/{id}/grandchildren. Source operation: getMetadataGrandchildren.
pub mod get_metadata_grandchildren;
/// GET /library/metadata/{id}/nearest. Source operation: getNearestMetadata.
pub mod get_nearest_metadata;
/// POST /library/metadata/{id}/posters. Source operation: uploadPoster.
pub mod upload_poster;
/// PUT /library/optimize. Source operation: optimizeDatabase.
pub mod optimize_database;
/// PUT /library/parts/{partId}. Source operation: setStreamSelection.
pub mod set_stream_selection;
/// GET /library/parts/{partId}/indexes/{index}. Source operation: getPartIndex.
pub mod get_part_index;
/// GET /library/parts/{partId}/indexes/{index}/{offset}. Source operation: getImageFromBif.
pub mod get_image_from_bif;
/// GET /library/parts/{partId}/{changestamp}/{filename}. Source operation: getMediaPart.
pub mod get_media_part;
/// GET /library/people/{personId}. Source operation: getPerson.
pub mod get_person;
/// GET /library/people/{personId}/media. Source operation: listPersonMedia.
pub mod list_person_media;
/// GET /library/randomArtwork. Source operation: getRandomArtwork.
pub mod get_random_artwork;
/// GET /library/recentlyAdded. Source operation: getRecentlyAddedGlobal.
pub mod get_recently_added_global;
/// GET /library/search. Source operation: searchDiscover.
pub mod search_discover;
/// GET /library/sections. Source operation: getLibrarySectionsFallback.
pub mod get_library_sections_fallback;
/// POST /library/sections. Source operation: addSection.
pub mod add_section;
/// GET /library/sections/all. Source operation: getSections.
pub mod get_sections;
/// DELETE /library/sections/all/refresh. Source operation: stopAllRefreshes.
pub mod stop_all_refreshes;
/// GET /library/sections/prefs. Source operation: getSectionsPrefs.
pub mod get_sections_prefs;
/// POST /library/sections/refresh. Source operation: refreshSectionsMetadata.
pub mod refresh_sections_metadata;
/// GET /library/sections/watchlist/all. Source operation: getWatchlist.
pub mod get_watchlist;
/// DELETE /library/sections/{sectionId}. Source operation: deleteLibrarySection.
pub mod delete_library_section;
/// GET /library/sections/{sectionId}. Source operation: getLibraryDetails.
pub mod get_library_details;
/// PUT /library/sections/{sectionId}. Source operation: editSection.
pub mod edit_section;
/// GET /library/sections/{sectionId}/albums. Source operation: getAlbums.
pub mod get_albums;
/// GET /library/sections/{sectionId}/all. Source operation: listContent.
pub mod list_content;
/// PUT /library/sections/{sectionId}/all. Source operation: updateItems.
pub mod update_items;
/// GET /library/sections/{sectionId}/allLeaves. Source operation: getAllLeaves.
pub mod get_all_leaves;
/// PUT /library/sections/{sectionId}/analyze. Source operation: startAnalysis.
pub mod start_analysis;
/// GET /library/sections/{sectionId}/arts. Source operation: getArts.
pub mod get_arts;
/// GET /library/sections/{sectionId}/autocomplete. Source operation: autocomplete.
pub mod autocomplete;
/// GET /library/sections/{sectionId}/categories. Source operation: getCategories.
pub mod get_categories;
/// GET /library/sections/{sectionId}/cluster. Source operation: getCluster.
pub mod get_cluster;
/// GET /library/sections/{sectionId}/collections. Source operation: getCollections.
pub mod get_collections;
/// DELETE /library/sections/{sectionId}/collection/{collectionId}. Source operation: deleteCollection.
pub mod delete_collection;
/// GET /library/sections/{sectionId}/common. Source operation: getCommon.
pub mod get_common;
/// GET /library/sections/{sectionId}/composite/{updatedAt}. Source operation: getSectionImage.
pub mod get_section_image;
/// GET /library/sections/{sectionId}/computePath. Source operation: getSonicPath.
pub mod get_sonic_path;
/// GET /library/sections/{sectionId}/contentRating. Source operation: getByContentRating.
pub mod get_by_content_rating;
/// GET /library/sections/{sectionId}/decade. Source operation: getByDecade.
pub mod get_by_decade;
/// PUT /library/sections/{sectionId}/emptyTrash. Source operation: emptyTrashPut.
pub mod empty_trash_put;
/// GET /library/sections/{sectionId}/filters. Source operation: getSectionFilters.
pub mod get_section_filters;
/// GET /library/sections/{sectionId}/firstCharacter. Source operation: getFirstCharacters.
pub mod get_first_characters;
/// GET /library/sections/{sectionId}/folder. Source operation: getSectionFolder.
pub mod get_section_folder;
/// DELETE /library/sections/{sectionId}/indexes. Source operation: deleteIndexes.
pub mod delete_indexes;
/// DELETE /library/sections/{sectionId}/intros. Source operation: deleteIntros.
pub mod delete_intros;
/// GET /library/sections/{sectionId}/label. Source operation: getSectionLabels.
pub mod get_section_labels;
/// GET /library/sections/{sectionId}/location. Source operation: getFolders.
pub mod get_folders;
/// GET /library/sections/{sectionId}/moment. Source operation: listMoments.
pub mod list_moments;
/// GET /library/sections/{sectionId}/nearest. Source operation: getSonicallySimilar.
pub mod get_sonically_similar;
/// GET /library/sections/{sectionId}/newest. Source operation: getNewestForSection.
pub mod get_newest_for_section;
/// GET /library/sections/{sectionId}/onDeck. Source operation: getOnDeckForSection.
pub mod get_on_deck_for_section;
/// GET /library/sections/{sectionId}/prefs. Source operation: getSectionPreferences.
pub mod get_section_preferences;
/// PUT /library/sections/{sectionId}/prefs. Source operation: setSectionPreferences.
pub mod set_section_preferences;
/// GET /library/sections/{sectionId}/recentlyAdded. Source operation: getRecentlyAddedForSection.
pub mod get_recently_added_for_section;
/// DELETE /library/sections/{sectionId}/refresh. Source operation: cancelRefresh.
pub mod cancel_refresh;
/// GET /library/sections/{sectionId}/refresh. Source operation: refreshSection.
pub mod refresh_section;
/// POST /library/sections/{sectionId}/refresh. Source operation: refreshSectionPost.
pub mod refresh_section_post;
/// GET /library/sections/{sectionId}/resolution. Source operation: getByResolution.
pub mod get_by_resolution;
/// GET /library/sections/{sectionId}/search. Source operation: searchSection.
pub mod search_section;
/// GET /library/sections/{sectionId}/sorts. Source operation: getAvailableSorts.
pub mod get_available_sorts;
/// GET /library/sections/{sectionId}/timeline. Source operation: getSectionTimeline.
pub mod get_section_timeline;
/// GET /library/sections/{sectionId}/unwatched. Source operation: getUnwatchedForSection.
pub mod get_unwatched_for_section;
/// GET /library/sections/{sectionId}/year. Source operation: getByYear.
pub mod get_by_year;
/// DELETE /library/streams/{streamId}.{ext}. Source operation: deleteStream.
pub mod delete_stream;
/// GET /library/streams/{streamId}.{ext}. Source operation: getStream.
pub mod get_stream;
/// PUT /library/streams/{streamId}.{ext}. Source operation: setStreamOffset.
pub mod set_stream_offset;
/// GET /library/streams/{streamId}/levels. Source operation: getStreamLevels.
pub mod get_stream_levels;
/// GET /library/streams/{streamId}/loudness. Source operation: getStreamLoudness.
pub mod get_stream_loudness;
/// GET /library/tags. Source operation: getTags.
pub mod get_tags;
/// GET /livetv/dvrs. Source operation: listDVRs.
pub mod list_dv_rs;
/// POST /livetv/dvrs. Source operation: createDVR.
pub mod create_dvr;
/// DELETE /livetv/dvrs/{dvrId}. Source operation: deleteDVR.
pub mod delete_dvr;
/// GET /livetv/dvrs/{dvrId}. Source operation: getDVR.
pub mod get_dvr;
/// PATCH /livetv/dvrs/{dvrId}. Source operation: patchDVRSettings.
pub mod patch_dvr_settings;
/// PUT /livetv/dvrs/{dvrId}. Source operation: updateDVRSettings.
pub mod update_dvr_settings;
/// GET /livetv/dvrs/{dvrId}/channels. Source operation: getDVRChannels.
pub mod get_dvr_channels;
/// POST /livetv/dvrs/{dvrId}/channels/{channel}/tune. Source operation: tuneChannel.
pub mod tune_channel;
/// DELETE /livetv/dvrs/{dvrId}/devices/{deviceId}. Source operation: removeDeviceFromDVR.
pub mod remove_device_from_dvr;
/// PUT /livetv/dvrs/{dvrId}/devices/{deviceId}. Source operation: addDeviceToDVR.
pub mod add_device_to_dvr;
/// GET /livetv/dvrs/{dvrId}/guide. Source operation: getDVRGuide.
pub mod get_dvr_guide;
/// DELETE /livetv/dvrs/{dvrId}/lineups. Source operation: deleteLineup.
pub mod delete_lineup;
/// PUT /livetv/dvrs/{dvrId}/lineups. Source operation: addLineup.
pub mod add_lineup;
/// PUT /livetv/dvrs/{dvrId}/prefs. Source operation: setDVRPreferences.
pub mod set_dvr_preferences;
/// GET /livetv/dvrs/{dvrId}/recordings. Source operation: getDVRRecordingsByDVR.
pub mod get_dvr_recordings_by_dvr;
/// DELETE /livetv/dvrs/{dvrId}/reloadGuide. Source operation: stopDVRReload.
pub mod stop_dvr_reload;
/// POST /livetv/dvrs/{dvrId}/reloadGuide. Source operation: reloadGuide.
pub mod reload_guide;
/// GET /livetv/epg/channelmap. Source operation: computeChannelMap.
pub mod compute_channel_map;
/// GET /livetv/epg/channels. Source operation: getChannels.
pub mod get_channels;
/// GET /livetv/epg/countries. Source operation: getCountries.
pub mod get_countries;
/// GET /livetv/epg/countries/{country}/{epgId}/lineups. Source operation: getCountriesLineups.
pub mod get_countries_lineups;
/// GET /livetv/epg/countries/{country}/{epgId}/regions. Source operation: getCountryRegions.
pub mod get_country_regions;
/// GET /livetv/epg/countries/{country}/{epgId}/regions/{region}/lineups. Source operation: listLineups.
pub mod list_lineups;
/// GET /livetv/epg/languages. Source operation: getAllLanguages.
pub mod get_all_languages;
/// GET /livetv/epg/lineup. Source operation: getLineup.
pub mod get_lineup;
/// GET /livetv/epg/lineupchannels. Source operation: getLineupChannels.
pub mod get_lineup_channels;
/// GET /livetv/sessions. Source operation: getSessions.
pub mod get_sessions;
/// DELETE /livetv/sessions/{sessionId}. Source operation: deleteLiveTVSession.
pub mod delete_live_tv_session;
/// GET /livetv/sessions/{sessionId}. Source operation: getLiveTVSession.
pub mod get_live_tv_session;
/// GET /livetv/sessions/{sessionId}/{consumerId}/index.m3u8. Source operation: getSessionPlaylistIndex.
pub mod get_session_playlist_index;
/// GET /livetv/sessions/{sessionId}/{consumerId}/{segmentId}. Source operation: getSessionSegment.
pub mod get_session_segment;
/// POST /log. Source operation: writeLog.
pub mod write_log;
/// PUT /log. Source operation: writeMessage.
pub mod write_message;
/// POST /log/networked. Source operation: enablePapertrail.
pub mod enable_papertrail;
/// GET /media/grabbers. Source operation: getAvailableGrabbers.
pub mod get_available_grabbers;
/// GET /media/grabbers/devices. Source operation: listDevices.
pub mod list_devices;
/// POST /media/grabbers/devices. Source operation: addDevice.
pub mod add_device;
/// GET /media/grabbers/devices/discover. Source operation: discoverDevices.
pub mod discover_devices;
/// DELETE /media/grabbers/devices/{deviceId}. Source operation: removeDevice.
pub mod remove_device;
/// GET /media/grabbers/devices/{deviceId}. Source operation: getDeviceDetails.
pub mod get_device_details;
/// PUT /media/grabbers/devices/{deviceId}. Source operation: modifyDevice.
pub mod modify_device;
/// PUT /media/grabbers/devices/{deviceId}/channelmap. Source operation: setChannelmap.
pub mod set_channelmap;
/// GET /media/grabbers/devices/{deviceId}/channels. Source operation: getDevicesChannels.
pub mod get_devices_channels;
/// PUT /media/grabbers/devices/{deviceId}/prefs. Source operation: setDevicePreferences.
pub mod set_device_preferences;
/// DELETE /media/grabbers/devices/{deviceId}/scan. Source operation: stopScan.
pub mod stop_scan;
/// POST /media/grabbers/devices/{deviceId}/scan. Source operation: scan.
pub mod scan;
/// GET /media/grabbers/devices/{deviceId}/thumb/{version}. Source operation: getThumb.
pub mod get_thumb;
/// DELETE /media/grabbers/operations/{operationId}. Source operation: cancelGrab.
pub mod cancel_grab;
/// GET /media/providers. Source operation: listProviders.
pub mod list_providers;
/// POST /media/providers. Source operation: addProvider.
pub mod add_provider;
/// POST /media/providers/refresh. Source operation: refreshProviders.
pub mod refresh_providers;
/// DELETE /media/providers/{provider}. Source operation: deleteMediaProvider.
pub mod delete_media_provider;
/// GET /media/subscriptions. Source operation: getAllSubscriptions.
pub mod get_all_subscriptions;
/// POST /media/subscriptions. Source operation: createSubscription.
pub mod create_subscription;
/// POST /media/subscriptions/process. Source operation: processSubscriptions.
pub mod process_subscriptions;
/// GET /media/subscriptions/scheduled. Source operation: getScheduledRecordings.
pub mod get_scheduled_recordings;
/// GET /media/subscriptions/template. Source operation: getTemplate.
pub mod get_template;
/// DELETE /media/subscriptions/{subscriptionId}. Source operation: deleteSubscription.
pub mod delete_subscription;
/// GET /media/subscriptions/{subscriptionId}. Source operation: getSubscription.
pub mod get_subscription;
/// PUT /media/subscriptions/{subscriptionId}. Source operation: editSubscriptionPreferences.
pub mod edit_subscription_preferences;
/// PUT /media/subscriptions/{subscriptionId}/move. Source operation: reorderSubscription.
pub mod reorder_subscription;
/// GET /myplex/account. Source operation: getMyPlexAccount.
pub mod get_my_plex_account;
/// POST /myplex/claim. Source operation: claimServer.
pub mod claim_server;
/// PUT /myplex/refreshReachability. Source operation: refreshReachability.
pub mod refresh_reachability;
/// GET /photo/:/transcode. Source operation: transcodeImage.
pub mod transcode_image;
/// GET /ping. Source operation: ping.
pub mod ping;
/// POST /pins.xml. Source operation: createLegacyPin.
pub mod create_legacy_pin;
/// POST /pins. Source operation: createOAuthPin.
pub mod create_o_auth_pin;
/// PUT /pins/link. Source operation: linkOAuthPin.
pub mod link_o_auth_pin;
/// GET /pins/{pinId}. Source operation: getOAuthPin.
pub mod get_o_auth_pin;
/// POST /playQueues. Source operation: createPlayQueue.
pub mod create_play_queue;
/// GET /playQueues/1. Source operation: getConversionQueue.
pub mod get_conversion_queue;
/// GET /playQueues/{playQueueId}. Source operation: getPlayQueue.
pub mod get_play_queue;
/// PUT /playQueues/{playQueueId}. Source operation: addToPlayQueue.
pub mod add_to_play_queue;
/// DELETE /playQueues/{playQueueId}/items. Source operation: clearPlayQueue.
pub mod clear_play_queue;
/// DELETE /playQueues/{playQueueId}/items/{playQueueItemId}. Source operation: deletePlayQueueItem.
pub mod delete_play_queue_item;
/// PUT /playQueues/{playQueueId}/items/{playQueueItemId}/move. Source operation: movePlayQueueItem.
pub mod move_play_queue_item;
/// PUT /playQueues/{playQueueId}/reset. Source operation: resetPlayQueue.
pub mod reset_play_queue;
/// PUT /playQueues/{playQueueId}/shuffle. Source operation: shuffle.
pub mod shuffle;
/// PUT /playQueues/{playQueueId}/unshuffle. Source operation: unshuffle.
pub mod unshuffle;
/// POST /player/playback/audioStream. Source operation: playerAudioStream.
pub mod player_audio_stream;
/// POST /player/playback/mute. Source operation: playerMute.
pub mod player_mute;
/// POST /player/playback/pause. Source operation: playerPause.
pub mod player_pause;
/// POST /player/playback/play. Source operation: playerPlay.
pub mod player_play;
/// POST /player/playback/playMedia. Source operation: playerPlayMedia.
pub mod player_play_media;
/// POST /player/playback/refreshPlayQueue. Source operation: playerRefreshplayqueue.
pub mod player_refreshplayqueue;
/// POST /player/playback/seek. Source operation: playerSeek.
pub mod player_seek;
/// POST /player/playback/setParameters. Source operation: playerSetParameters.
pub mod player_set_parameters;
/// POST /player/playback/setRating. Source operation: playerSetRating.
pub mod player_set_rating;
/// POST /player/playback/setState. Source operation: playerSetState.
pub mod player_set_state;
/// POST /player/playback/setStreams. Source operation: playerSetStreams.
pub mod player_set_streams;
/// POST /player/playback/setTextStream. Source operation: playerSetTextStream.
pub mod player_set_text_stream;
/// POST /player/playback/setViewOffset. Source operation: playerSetViewOffset.
pub mod player_set_view_offset;
/// POST /player/playback/skipBy. Source operation: playerSkipBy.
pub mod player_skip_by;
/// POST /player/playback/skipTo. Source operation: playerSkipTo.
pub mod player_skip_to;
/// POST /player/playback/stepBack. Source operation: playerStepback.
pub mod player_stepback;
/// POST /player/playback/stepForward. Source operation: playerStepforward.
pub mod player_stepforward;
/// POST /player/playback/stop. Source operation: playerStop.
pub mod player_stop;
/// POST /player/playback/subtitleStream. Source operation: playerSubtitleStream.
pub mod player_subtitle_stream;
/// POST /player/playback/unmute. Source operation: playerUnmute.
pub mod player_unmute;
/// POST /player/playback/videoStream. Source operation: playerVideoStream.
pub mod player_video_stream;
/// POST /player/playback/volume. Source operation: playerVolume.
pub mod player_volume;
/// GET /player/resources. Source operation: getClientResources.
pub mod get_client_resources;
/// GET /player/timeline/poll. Source operation: playerPollTimeline.
pub mod player_poll_timeline;
/// GET /playlists. Source operation: listPlaylists.
pub mod list_playlists;
/// POST /playlists. Source operation: createPlaylist.
pub mod create_playlist;
/// POST /playlists/upload. Source operation: uploadPlaylist.
pub mod upload_playlist;
/// DELETE /playlists/{playlistId}. Source operation: deletePlaylist.
pub mod delete_playlist;
/// GET /playlists/{playlistId}. Source operation: getPlaylist.
pub mod get_playlist;
/// PUT /playlists/{playlistId}. Source operation: updatePlaylist.
pub mod update_playlist;
/// GET /playlists/{playlistId}/generators. Source operation: getPlaylistGenerators.
pub mod get_playlist_generators;
/// DELETE /playlists/{playlistId}/items. Source operation: clearPlaylistItems.
pub mod clear_playlist_items;
/// GET /playlists/{playlistId}/items. Source operation: getPlaylistItems.
pub mod get_playlist_items;
/// PUT /playlists/{playlistId}/items. Source operation: addPlaylistItems.
pub mod add_playlist_items;
/// DELETE /playlists/{playlistId}/items/{generatorId}. Source operation: deletePlaylistItem.
pub mod delete_playlist_item;
/// GET /playlists/{playlistId}/items/{generatorId}. Source operation: getPlaylistGenerator.
pub mod get_playlist_generator;
/// PUT /playlists/{playlistId}/items/{generatorId}. Source operation: modifyPlaylistGenerator.
pub mod modify_playlist_generator;
/// GET /playlists/{playlistId}/items/{generatorId}/items. Source operation: getPlaylistGeneratorItems.
pub mod get_playlist_generator_items;
/// PUT /playlists/{playlistId}/items/{generatorId}/{metadataId}/{action}. Source operation: refreshPlaylist.
pub mod refresh_playlist;
/// PUT /playlists/{playlistId}/items/{playlistItemId}/move. Source operation: movePlaylistItem.
pub mod move_playlist_item;
/// GET /resources. Source operation: getServerResources.
pub mod get_server_resources;
/// GET /security/resources. Source operation: getSourceConnectionInformation.
pub mod get_source_connection_information;
/// POST /security/token. Source operation: createTransientToken.
pub mod create_transient_token;
/// GET /server. Source operation: getUserServer.
pub mod get_user_server;
/// GET /servers. Source operation: getLocalServers.
pub mod get_local_servers;
/// GET /servers/{machineId}. Source operation: getServerDetails.
pub mod get_server_details;
/// POST /servers/{machineId}/shared_servers. Source operation: shareServerLegacy.
pub mod share_server_legacy;
/// GET /server/access_tokens. Source operation: getServerAccessTokens.
pub mod get_server_access_tokens;
/// GET /server/users/features. Source operation: getServerUserFeatures.
pub mod get_server_user_features;
/// GET /services/browse. Source operation: browseFilesystem.
pub mod browse_filesystem;
/// GET /services/browse/{base64path}. Source operation: browseFilesystemPath.
pub mod browse_filesystem_path;
/// GET /services/ultrablur/colors. Source operation: getColors.
pub mod get_colors;
/// GET /services/ultrablur/image. Source operation: getImage.
pub mod get_image;
/// POST /shared_servers. Source operation: shareServer.
pub mod share_server;
/// DELETE /sharings/{userId}. Source operation: removeShare.
pub mod remove_share;
/// PUT /sharings/{userId}. Source operation: updateShare.
pub mod update_share;
/// GET /statistics/bandwidth. Source operation: getBandwidthStatistics.
pub mod get_bandwidth_statistics;
/// GET /statistics/resources. Source operation: getResourceStatistics.
pub mod get_resource_statistics;
/// GET /status/sessions. Source operation: listSessions.
pub mod list_sessions;
/// GET /status/sessions/background. Source operation: getBackgroundTasks.
pub mod get_background_tasks;
/// GET /status/sessions/history/all. Source operation: listPlaybackHistory.
pub mod list_playback_history;
/// DELETE /status/sessions/history/{historyId}. Source operation: deleteHistory.
pub mod delete_history;
/// GET /status/sessions/history/{historyId}. Source operation: getHistoryItem.
pub mod get_history_item;
/// POST /status/sessions/terminate. Source operation: terminateSession.
pub mod terminate_session;
/// GET /system/agents. Source operation: getMetadataAgents.
pub mod get_metadata_agents;
/// GET /transcode/sessions. Source operation: getTranscodeSessions.
pub mod get_transcode_sessions;
/// PUT /updater/apply. Source operation: applyUpdates.
pub mod apply_updates;
/// PUT /updater/check. Source operation: checkUpdates.
pub mod check_updates;
/// GET /updater/status. Source operation: getUpdatesStatus.
pub mod get_updates_status;
/// GET /user. Source operation: getTokenDetails.
pub mod get_token_details;
/// GET /users. Source operation: getUsers.
pub mod get_users;
/// GET /users/account.json. Source operation: getAccountJSON.
pub mod get_account_json;
/// GET /users/account. Source operation: getAccountXML.
pub mod get_account_xml;
/// POST /users/password. Source operation: changePassword.
pub mod change_password;
/// POST /users/signin. Source operation: postUsersSignInData.
pub mod post_users_sign_in_data;
/// DELETE /users/signout. Source operation: signOut.
pub mod sign_out;
/// PUT /user/view_state_sync. Source operation: updateViewStateSync.
pub mod update_view_state_sync;
/// GET /user/{uuid}/settings/opt_outs. Source operation: getUserOptOuts.
pub mod get_user_opt_outs;
/// GET /webhooks. Source operation: getWebhooks.
pub mod get_webhooks;
/// POST /webhooks. Source operation: addWebhook.
pub mod add_webhook;
/// GET /{transcodeType}/:/transcode/universal/decision. Source operation: makeDecision.
pub mod make_decision;
/// POST /{transcodeType}/:/transcode/universal/fallback. Source operation: triggerFallback.
pub mod trigger_fallback;
/// GET /{transcodeType}/:/transcode/universal/session/{sessionId}/{segmentId}.m4s. Source operation: getDASHSegment.
pub mod get_dash_segment;
/// GET /{transcodeType}/:/transcode/universal/session/{sessionId}/{segmentId}.ts. Source operation: getHLSSegment.
pub mod get_hls_segment;
/// GET /{transcodeType}/:/transcode/universal/start.{extension}. Source operation: startTranscodeSession.
pub mod start_transcode_session;
/// GET /{transcodeType}/:/transcode/universal/subtitles. Source operation: transcodeSubtitles.
pub mod transcode_subtitles;
