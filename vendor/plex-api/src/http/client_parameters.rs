//! Header parameters that a client sends with every operation that declares them.
use super::{Operation, SdkError, representation_error, validation_error};

/// Values that belong to the client and not to one call.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientParameters {
    /// An opaque identifier unique to the client. Sent as the header X-Plex-Client-Identifier with 322 operations, which need it. Example: abc123
    pub client_identifier: Option<String>,
    /// A relatively friendly name for the client device. Sent as the header X-Plex-Device with 321 operations, which work without it. Example: Roku 3
    pub device: Option<String>,
    /// A friendly name for the client. Sent as the header X-Plex-Device-Name with 321 operations, which work without it. Example: Living Room TV
    pub device_name: Option<String>,
    /// The device vendor. Sent as the header X-Plex-Device-Vendor with 321 operations, which work without it. Example: Roku
    pub device_vendor: Option<String>,
    /// The marketplace on which the client application is distributed. Sent as the header X-Plex-Marketplace with 321 operations, which work without it. Example: googlePlay
    pub marketplace: Option<String>,
    /// A potentially less friendly identifier for the device model. Sent as the header X-Plex-Model with 321 operations, which work without it. Example: 4200X
    pub model: Option<String>,
    /// The platform of the client. Sent as the header X-Plex-Platform with 321 operations, which work without it. Example: Roku
    pub platform: Option<String>,
    /// The version of the platform. Sent as the header X-Plex-Platform-Version with 321 operations, which work without it. Example: 4.3 build 1057
    pub platform_version: Option<String>,
    /// The name of the client product. Sent as the header X-Plex-Product with 321 operations, which work without it. Example: Plex for Roku
    pub product: Option<String>,
    /// The version of the client application. Sent as the header X-Plex-Version with 321 operations, which work without it. Example: 2.4.1
    pub version: Option<String>,
}

impl ClientParameters {
    fn value(&self, member: &str) -> Option<&str> {
        match member {
            "client_identifier" => self.client_identifier.as_deref(),
            "device" => self.device.as_deref(),
            "device_name" => self.device_name.as_deref(),
            "device_vendor" => self.device_vendor.as_deref(),
            "marketplace" => self.marketplace.as_deref(),
            "model" => self.model.as_deref(),
            "platform" => self.platform.as_deref(),
            "platform_version" => self.platform_version.as_deref(),
            "product" => self.product.as_deref(),
            "version" => self.version.as_deref(),
            _ => None,
        }
    }

    pub(super) fn apply(
        &self,
        op: &Operation,
        headers: &mut Vec<(String, Vec<u8>)>,
    ) -> Result<(), SdkError> {
        for (member, name, required) in declared(op.operation_id) {
            match self.value(member) {
                Some(value) if value.contains(|c: char| c != '\t' && c.is_control()) => {
                    return Err(representation_error(
                        op.source,
                        op.source,
                        format!("control character in the client parameter {member}"),
                    ));
                }
                Some(value) => headers.push(((*name).into(), value.as_bytes().to_vec())),
                None if *required => {
                    return Err(validation_error(
                        op.source,
                        op.source,
                        format!("{member} is required: set it in ClientOptions::parameters"),
                    ));
                }
                None => {}
            }
        }
        Ok(())
    }
}

/// Member, header and whether the operation needs it.
fn declared(operation: &str) -> &'static [(&'static str, &'static str, bool)] {
    match operation {
        "getServerInfo"
        | "getNotifications"
        | "setPreferences"
        | "getPreference"
        | "getProgress"
        | "setRating"
        | "markPlayed"
        | "report"
        | "unscrobble"
        | "connectWebSocket"
        | "getSystemAccounts"
        | "addToWatchlist"
        | "removeFromContinueWatching"
        | "removeFromWatchlist"
        | "cancelActivity"
        | "acceptInvite"
        | "addUserWebhook"
        | "registerDeviceJWK"
        | "getAuthKeys"
        | "getAuthNonce"
        | "exchangeJWTToken"
        | "stopTask"
        | "startTask"
        | "getClaimToken"
        | "getClients"
        | "getCloudServer"
        | "getSystemDevices"
        | "downloadDatabaseDiagnostics"
        | "downloadLogBundle"
        | "getDownloadQueue"
        | "addDownloadQueueItems"
        | "listDownloadQueueItems"
        | "removeDownloadQueueItems"
        | "getDownloadQueueItems"
        | "restartProcessingDownloadQueueItems"
        | "getItemDecision"
        | "getDownloadQueueMedia"
        | "getPlexDownloads"
        | "getFriends"
        | "getGeoIP"
        | "getHomeUsers"
        | "createHomeUser"
        | "updateRestrictedUser"
        | "switchHomeUser"
        | "deleteHomeUser"
        | "updateHomeUser"
        | "getAllHubs"
        | "getContinueWatching"
        | "getContinueWatchingItems"
        | "getHomeRecentlyAdded"
        | "getHubItems"
        | "getMetadataHubs"
        | "getPostplayHubs"
        | "getRelatedHubs"
        | "getPromotedHubs"
        | "searchHubs"
        | "voiceSearchHubs"
        | "getSectionHubs"
        | "resetSectionDefaults"
        | "listHubs"
        | "createCustomHub"
        | "moveHub"
        | "deleteCustomHub"
        | "updateHubVisibility"
        | "getIP"
        | "getLibraryItems"
        | "createCollection"
        | "getCollectionImage"
        | "getCollectionItems"
        | "addCollectionItems"
        | "updateCollectionItem"
        | "moveCollectionItem"
        | "ingestTransientItem"
        | "getLibraryMatches"
        | "getChapterImage"
        | "getAugmentationStatus"
        | "deleteMetadataItem"
        | "getMetadataItem"
        | "editMetadataItem"
        | "detectAds"
        | "getAllItemLeaves"
        | "analyzeMetadata"
        | "generateThumbs"
        | "detectCredits"
        | "getExtras"
        | "addExtras"
        | "getFile"
        | "startBifGeneration"
        | "detectIntros"
        | "createMarker"
        | "deleteMarker"
        | "editMarker"
        | "matchItem"
        | "listMatches"
        | "deleteMediaItem"
        | "mergeItems"
        | "setItemPreferences"
        | "refreshItemsMetadata"
        | "getRelatedItems"
        | "listSimilar"
        | "splitItem"
        | "getSubtitles"
        | "getItemTree"
        | "unmatch"
        | "listTopUsers"
        | "detectVoiceActivity"
        | "setItemArtwork"
        | "updateItemArtwork"
        | "getItemArtwork"
        | "uploadArt"
        | "getMetadataChildren"
        | "getMetadataGrandchildren"
        | "getNearestMetadata"
        | "uploadPoster"
        | "optimizeDatabase"
        | "setStreamSelection"
        | "getPartIndex"
        | "getImageFromBif"
        | "getMediaPart"
        | "getPerson"
        | "listPersonMedia"
        | "getRandomArtwork"
        | "getRecentlyAddedGlobal"
        | "searchDiscover"
        | "addSection"
        | "getSectionsPrefs"
        | "refreshSectionsMetadata"
        | "getWatchlist"
        | "deleteLibrarySection"
        | "getLibraryDetails"
        | "editSection"
        | "getAlbums"
        | "listContent"
        | "updateItems"
        | "getAllLeaves"
        | "startAnalysis"
        | "getArts"
        | "autocomplete"
        | "getCategories"
        | "getCluster"
        | "getCollections"
        | "deleteCollection"
        | "getCommon"
        | "getSectionImage"
        | "getSonicPath"
        | "getByContentRating"
        | "getByDecade"
        | "emptyTrashPut"
        | "getSectionFilters"
        | "getFirstCharacters"
        | "deleteIndexes"
        | "deleteIntros"
        | "getSectionLabels"
        | "getFolders"
        | "listMoments"
        | "getSonicallySimilar"
        | "getNewestForSection"
        | "getOnDeckForSection"
        | "getSectionPreferences"
        | "setSectionPreferences"
        | "getRecentlyAddedForSection"
        | "cancelRefresh"
        | "refreshSection"
        | "refreshSectionPost"
        | "getByResolution"
        | "searchSection"
        | "getAvailableSorts"
        | "getSectionTimeline"
        | "getUnwatchedForSection"
        | "getByYear"
        | "deleteStream"
        | "getStream"
        | "setStreamOffset"
        | "getStreamLevels"
        | "getStreamLoudness"
        | "getTags"
        | "createDVR"
        | "deleteDVR"
        | "getDVR"
        | "patchDVRSettings"
        | "updateDVRSettings"
        | "getDVRChannels"
        | "tuneChannel"
        | "removeDeviceFromDVR"
        | "addDeviceToDVR"
        | "getDVRGuide"
        | "deleteLineup"
        | "addLineup"
        | "setDVRPreferences"
        | "getDVRRecordingsByDVR"
        | "stopDVRReload"
        | "reloadGuide"
        | "computeChannelMap"
        | "getChannels"
        | "getCountriesLineups"
        | "getCountryRegions"
        | "listLineups"
        | "getLineup"
        | "getLineupChannels"
        | "deleteLiveTVSession"
        | "getLiveTVSession"
        | "getSessionPlaylistIndex"
        | "getSessionSegment"
        | "writeMessage"
        | "enablePapertrail"
        | "getAvailableGrabbers"
        | "addDevice"
        | "removeDevice"
        | "getDeviceDetails"
        | "modifyDevice"
        | "setChannelmap"
        | "getDevicesChannels"
        | "setDevicePreferences"
        | "stopScan"
        | "scan"
        | "getThumb"
        | "cancelGrab"
        | "addProvider"
        | "deleteMediaProvider"
        | "getAllSubscriptions"
        | "createSubscription"
        | "getTemplate"
        | "deleteSubscription"
        | "getSubscription"
        | "editSubscriptionPreferences"
        | "reorderSubscription"
        | "claimServer"
        | "transcodeImage"
        | "createOAuthPin"
        | "getOAuthPin"
        | "createPlayQueue"
        | "getConversionQueue"
        | "getPlayQueue"
        | "addToPlayQueue"
        | "clearPlayQueue"
        | "deletePlayQueueItem"
        | "movePlayQueueItem"
        | "resetPlayQueue"
        | "shuffle"
        | "unshuffle"
        | "playerAudioStream"
        | "playerMute"
        | "playerPause"
        | "playerPlay"
        | "playerPlayMedia"
        | "playerRefreshplayqueue"
        | "playerSeek"
        | "playerSetParameters"
        | "playerSetRating"
        | "playerSetState"
        | "playerSetStreams"
        | "playerSetTextStream"
        | "playerSetViewOffset"
        | "playerSkipBy"
        | "playerSkipTo"
        | "playerStepback"
        | "playerStepforward"
        | "playerStop"
        | "playerSubtitleStream"
        | "playerUnmute"
        | "playerVideoStream"
        | "playerVolume"
        | "getClientResources"
        | "playerPollTimeline"
        | "listPlaylists"
        | "createPlaylist"
        | "uploadPlaylist"
        | "deletePlaylist"
        | "getPlaylist"
        | "updatePlaylist"
        | "getPlaylistGenerators"
        | "clearPlaylistItems"
        | "getPlaylistItems"
        | "addPlaylistItems"
        | "deletePlaylistItem"
        | "getPlaylistGenerator"
        | "modifyPlaylistGenerator"
        | "getPlaylistGeneratorItems"
        | "refreshPlaylist"
        | "movePlaylistItem"
        | "getSourceConnectionInformation"
        | "createTransientToken"
        | "getUserServer"
        | "getLocalServers"
        | "getServerDetails"
        | "shareServerLegacy"
        | "getServerAccessTokens"
        | "getServerUserFeatures"
        | "browseFilesystem"
        | "browseFilesystemPath"
        | "getColors"
        | "getImage"
        | "shareServer"
        | "removeShare"
        | "updateShare"
        | "getBandwidthStatistics"
        | "getResourceStatistics"
        | "listPlaybackHistory"
        | "deleteHistory"
        | "getHistoryItem"
        | "terminateSession"
        | "getMetadataAgents"
        | "applyUpdates"
        | "checkUpdates"
        | "getTokenDetails"
        | "getUsers"
        | "getAccountJSON"
        | "getAccountXML"
        | "changePassword"
        | "postUsersSignInData"
        | "signOut"
        | "updateViewStateSync"
        | "getUserOptOuts"
        | "getWebhooks"
        | "addWebhook"
        | "makeDecision"
        | "triggerFallback"
        | "getDASHSegment"
        | "getHLSSegment"
        | "startTranscodeSession"
        | "transcodeSubtitles" => &[("client_identifier", "X-Plex-Client-Identifier", true), ("device", "X-Plex-Device", false), ("device_name", "X-Plex-Device-Name", false), ("device_vendor", "X-Plex-Device-Vendor", false), ("marketplace", "X-Plex-Marketplace", false), ("model", "X-Plex-Model", false), ("platform", "X-Plex-Platform", false), ("platform_version", "X-Plex-Platform-Version", false), ("product", "X-Plex-Product", false), ("version", "X-Plex-Version", false)],
        "getServerResources" => &[("client_identifier", "X-Plex-Client-Identifier", true)],
        _ => &[],
    }
}
