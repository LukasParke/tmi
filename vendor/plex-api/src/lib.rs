//! Exact OpenAPI models and codecs with source-selected native async HTTP operations.
//!
//! The client is on by default, with the `reqwest-rustls` adapter. Use `default-features = false`
//! for models and codecs without any dependency, and add `http` for a custom transport.
#![forbid(unsafe_code)]
pub mod models;
pub mod codecs;
pub mod validation;
mod support;
mod json;
pub use support::{ExtraFieldError,JsonInteger,JsonNonNullValue,JsonNumber,JsonValue,Never,Nullable,NumberError,Presence};
pub use json::{JsonError,JsonErrorKind,JsonLimits,parse_json,parse_json_bytes,stringify_json};
#[cfg(feature="http")]
pub mod http;
#[cfg(feature="http")]
mod attribution;
#[cfg(feature="http")]
pub mod operations;
#[cfg(feature="http")]
pub use http::ClientParameters;
#[cfg(feature="http")]
pub use http::{ApiResponse,Client,ClientOptions,Credentials};
#[cfg(feature="reqwest-rustls")]
pub mod reqwest_transport;

#[cfg(feature="http")]
impl Credentials {
    /// Supply the source scheme token. Values are caller-owned.
    #[must_use]
    pub fn token(value: impl Into<String>) -> Self { Self::new().with_source_api_key(crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" },value) }
}
#[cfg(feature="http")]
impl<T:http::Transport> Client<T> {
    /// GET /. See [`operations::get_server_info::get_server_info`].
    pub async fn get_server_info(&self,input:operations::get_server_info::GetServerInfo) -> std::result::Result<operations::get_server_info::GetServerInfoSuccess,operations::get_server_info::GetServerInfoError> { operations::get_server_info::get_server_info(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_server_info_default(&self) -> std::result::Result<operations::get_server_info::GetServerInfoSuccess,operations::get_server_info::GetServerInfoError> { self.get_server_info(operations::get_server_info::GetServerInfo::new()).await }
    /// GET /:/eventsource/notifications. See [`operations::get_notifications::get_notifications`].
    pub async fn get_notifications(&self,input:operations::get_notifications::GetNotifications) -> std::result::Result<operations::get_notifications::GetNotificationsSuccess,operations::get_notifications::GetNotificationsError> where T::Body: 'static { operations::get_notifications::get_notifications(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_notifications_default(&self) -> std::result::Result<operations::get_notifications::GetNotificationsSuccess,operations::get_notifications::GetNotificationsError> where T::Body: 'static { self.get_notifications(operations::get_notifications::GetNotifications::new()).await }
    /// GET /:/prefs. See [`operations::get_all_preferences::get_all_preferences`].
    pub async fn get_all_preferences(&self,input:operations::get_all_preferences::GetAllPreferences) -> std::result::Result<operations::get_all_preferences::GetAllPreferencesSuccess,operations::get_all_preferences::GetAllPreferencesError> { operations::get_all_preferences::get_all_preferences(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_all_preferences_default(&self) -> std::result::Result<operations::get_all_preferences::GetAllPreferencesSuccess,operations::get_all_preferences::GetAllPreferencesError> { self.get_all_preferences(operations::get_all_preferences::GetAllPreferences::new()).await }
    /// PUT /:/prefs. See [`operations::set_preferences::set_preferences`].
    pub async fn set_preferences(&self,input:operations::set_preferences::SetPreferences) -> std::result::Result<operations::set_preferences::SetPreferencesSuccess,operations::set_preferences::SetPreferencesError> { operations::set_preferences::set_preferences(self,input).await }
    /// GET /:/prefs/get. See [`operations::get_preference::get_preference`].
    pub async fn get_preference(&self,input:operations::get_preference::GetPreference) -> std::result::Result<operations::get_preference::GetPreferenceSuccess,operations::get_preference::GetPreferenceError> { operations::get_preference::get_preference(self,input).await }
    /// GET /:/progress. See [`operations::get_progress::get_progress`].
    pub async fn get_progress(&self,input:operations::get_progress::GetProgress) -> std::result::Result<operations::get_progress::GetProgressSuccess,operations::get_progress::GetProgressError> { operations::get_progress::get_progress(self,input).await }
    /// PUT /:/rate. See [`operations::set_rating::set_rating`].
    pub async fn set_rating(&self,input:operations::set_rating::SetRating) -> std::result::Result<operations::set_rating::SetRatingSuccess,operations::set_rating::SetRatingError> { operations::set_rating::set_rating(self,input).await }
    /// PUT /:/scrobble. See [`operations::mark_played::mark_played`].
    pub async fn mark_played(&self,input:operations::mark_played::MarkPlayed) -> std::result::Result<operations::mark_played::MarkPlayedSuccess,operations::mark_played::MarkPlayedError> { operations::mark_played::mark_played(self,input).await }
    /// POST /:/timeline. See [`operations::report::report`].
    pub async fn report(&self,input:operations::report::Report) -> std::result::Result<operations::report::ReportSuccess,operations::report::ReportError> { operations::report::report(self,input).await }
    /// Call with every optional input absent.
    pub async fn report_default(&self) -> std::result::Result<operations::report::ReportSuccess,operations::report::ReportError> { self.report(operations::report::Report::new()).await }
    /// PUT /:/unscrobble. See [`operations::unscrobble::unscrobble`].
    pub async fn unscrobble(&self,input:operations::unscrobble::Unscrobble) -> std::result::Result<operations::unscrobble::UnscrobbleSuccess,operations::unscrobble::UnscrobbleError> { operations::unscrobble::unscrobble(self,input).await }
    /// GET /:/websockets/notifications. See [`operations::connect_web_socket::connect_web_socket`].
    pub async fn connect_web_socket(&self,input:operations::connect_web_socket::ConnectWebSocket) -> std::result::Result<operations::connect_web_socket::ConnectWebSocketSuccess,operations::connect_web_socket::ConnectWebSocketError> { operations::connect_web_socket::connect_web_socket(self,input).await }
    /// Call with every optional input absent.
    pub async fn connect_web_socket_default(&self) -> std::result::Result<operations::connect_web_socket::ConnectWebSocketSuccess,operations::connect_web_socket::ConnectWebSocketError> { self.connect_web_socket(operations::connect_web_socket::ConnectWebSocket::new()).await }
    /// GET /accounts. See [`operations::get_system_accounts::get_system_accounts`].
    pub async fn get_system_accounts(&self,input:operations::get_system_accounts::GetSystemAccounts) -> std::result::Result<operations::get_system_accounts::GetSystemAccountsSuccess,operations::get_system_accounts::GetSystemAccountsError> { operations::get_system_accounts::get_system_accounts(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_system_accounts_default(&self) -> std::result::Result<operations::get_system_accounts::GetSystemAccountsSuccess,operations::get_system_accounts::GetSystemAccountsError> { self.get_system_accounts(operations::get_system_accounts::GetSystemAccounts::new()).await }
    /// POST /actions/addToWatchlist. See [`operations::add_to_watchlist::add_to_watchlist`].
    pub async fn add_to_watchlist(&self,input:operations::add_to_watchlist::AddToWatchlist) -> std::result::Result<operations::add_to_watchlist::AddToWatchlistSuccess,operations::add_to_watchlist::AddToWatchlistError> { operations::add_to_watchlist::add_to_watchlist(self,input).await }
    /// PUT /actions/removeFromContinueWatching. See [`operations::remove_from_continue_watching::remove_from_continue_watching`].
    pub async fn remove_from_continue_watching(&self,input:operations::remove_from_continue_watching::RemoveFromContinueWatching) -> std::result::Result<operations::remove_from_continue_watching::RemoveFromContinueWatchingSuccess,operations::remove_from_continue_watching::RemoveFromContinueWatchingError> { operations::remove_from_continue_watching::remove_from_continue_watching(self,input).await }
    /// POST /actions/removeFromWatchlist. See [`operations::remove_from_watchlist::remove_from_watchlist`].
    pub async fn remove_from_watchlist(&self,input:operations::remove_from_watchlist::RemoveFromWatchlist) -> std::result::Result<operations::remove_from_watchlist::RemoveFromWatchlistSuccess,operations::remove_from_watchlist::RemoveFromWatchlistError> { operations::remove_from_watchlist::remove_from_watchlist(self,input).await }
    /// GET /activities. See [`operations::list_activities::list_activities`].
    pub async fn list_activities(&self,input:operations::list_activities::ListActivities) -> std::result::Result<operations::list_activities::ListActivitiesSuccess,operations::list_activities::ListActivitiesError> { operations::list_activities::list_activities(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_activities_default(&self) -> std::result::Result<operations::list_activities::ListActivitiesSuccess,operations::list_activities::ListActivitiesError> { self.list_activities(operations::list_activities::ListActivities::new()).await }
    /// DELETE /activities/{activityId}. See [`operations::cancel_activity::cancel_activity`].
    pub async fn cancel_activity(&self,input:operations::cancel_activity::CancelActivity) -> std::result::Result<operations::cancel_activity::CancelActivitySuccess,operations::cancel_activity::CancelActivityError> { operations::cancel_activity::cancel_activity(self,input).await }
    /// PUT /api/invites/requests/{inviteId}. See [`operations::accept_invite::accept_invite`].
    pub async fn accept_invite(&self,input:operations::accept_invite::AcceptInvite) -> std::result::Result<operations::accept_invite::AcceptInviteSuccess,operations::accept_invite::AcceptInviteError> { operations::accept_invite::accept_invite(self,input).await }
    /// GET /api/resources. See [`operations::get_legacy_resources::get_legacy_resources`].
    pub async fn get_legacy_resources(&self,input:operations::get_legacy_resources::GetLegacyResources) -> std::result::Result<operations::get_legacy_resources::GetLegacyResourcesSuccess,operations::get_legacy_resources::GetLegacyResourcesError> { operations::get_legacy_resources::get_legacy_resources(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_legacy_resources_default(&self) -> std::result::Result<operations::get_legacy_resources::GetLegacyResourcesSuccess,operations::get_legacy_resources::GetLegacyResourcesError> { self.get_legacy_resources(operations::get_legacy_resources::GetLegacyResources::new()).await }
    /// GET /api/users/. See [`operations::get_legacy_users::get_legacy_users`].
    pub async fn get_legacy_users(&self,input:operations::get_legacy_users::GetLegacyUsers) -> std::result::Result<operations::get_legacy_users::GetLegacyUsersSuccess,operations::get_legacy_users::GetLegacyUsersError> { operations::get_legacy_users::get_legacy_users(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_legacy_users_default(&self) -> std::result::Result<operations::get_legacy_users::GetLegacyUsersSuccess,operations::get_legacy_users::GetLegacyUsersError> { self.get_legacy_users(operations::get_legacy_users::GetLegacyUsers::new()).await }
    /// GET /api/v2/user/webhooks. See [`operations::get_user_webhooks::get_user_webhooks`].
    pub async fn get_user_webhooks(&self,input:operations::get_user_webhooks::GetUserWebhooks) -> std::result::Result<operations::get_user_webhooks::GetUserWebhooksSuccess,operations::get_user_webhooks::GetUserWebhooksError> { operations::get_user_webhooks::get_user_webhooks(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_user_webhooks_default(&self) -> std::result::Result<operations::get_user_webhooks::GetUserWebhooksSuccess,operations::get_user_webhooks::GetUserWebhooksError> { self.get_user_webhooks(operations::get_user_webhooks::GetUserWebhooks::new()).await }
    /// POST /api/v2/user/webhooks. See [`operations::add_user_webhook::add_user_webhook`].
    pub async fn add_user_webhook(&self,input:operations::add_user_webhook::AddUserWebhook) -> std::result::Result<operations::add_user_webhook::AddUserWebhookSuccess,operations::add_user_webhook::AddUserWebhookError> { operations::add_user_webhook::add_user_webhook(self,input).await }
    /// Call with every optional input absent.
    pub async fn add_user_webhook_default(&self) -> std::result::Result<operations::add_user_webhook::AddUserWebhookSuccess,operations::add_user_webhook::AddUserWebhookError> { self.add_user_webhook(operations::add_user_webhook::AddUserWebhook::new()).await }
    /// POST /auth/jwk. See [`operations::register_device_jwk::register_device_jwk`].
    pub async fn register_device_jwk(&self,input:operations::register_device_jwk::RegisterDeviceJwk) -> std::result::Result<operations::register_device_jwk::RegisterDeviceJwkSuccess,operations::register_device_jwk::RegisterDeviceJwkError> { operations::register_device_jwk::register_device_jwk(self,input).await }
    /// Call with every optional input absent.
    pub async fn register_device_jwk_default(&self) -> std::result::Result<operations::register_device_jwk::RegisterDeviceJwkSuccess,operations::register_device_jwk::RegisterDeviceJwkError> { self.register_device_jwk(operations::register_device_jwk::RegisterDeviceJwk::new()).await }
    /// GET /auth/keys. See [`operations::get_auth_keys::get_auth_keys`].
    pub async fn get_auth_keys(&self,input:operations::get_auth_keys::GetAuthKeys) -> std::result::Result<operations::get_auth_keys::GetAuthKeysSuccess,operations::get_auth_keys::GetAuthKeysError> { operations::get_auth_keys::get_auth_keys(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_auth_keys_default(&self) -> std::result::Result<operations::get_auth_keys::GetAuthKeysSuccess,operations::get_auth_keys::GetAuthKeysError> { self.get_auth_keys(operations::get_auth_keys::GetAuthKeys::new()).await }
    /// GET /auth/nonce. See [`operations::get_auth_nonce::get_auth_nonce`].
    pub async fn get_auth_nonce(&self,input:operations::get_auth_nonce::GetAuthNonce) -> std::result::Result<operations::get_auth_nonce::GetAuthNonceSuccess,operations::get_auth_nonce::GetAuthNonceError> { operations::get_auth_nonce::get_auth_nonce(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_auth_nonce_default(&self) -> std::result::Result<operations::get_auth_nonce::GetAuthNonceSuccess,operations::get_auth_nonce::GetAuthNonceError> { self.get_auth_nonce(operations::get_auth_nonce::GetAuthNonce::new()).await }
    /// POST /auth/token. See [`operations::exchange_jwt_token::exchange_jwt_token`].
    pub async fn exchange_jwt_token(&self,input:operations::exchange_jwt_token::ExchangeJwtToken) -> std::result::Result<operations::exchange_jwt_token::ExchangeJwtTokenSuccess,operations::exchange_jwt_token::ExchangeJwtTokenError> { operations::exchange_jwt_token::exchange_jwt_token(self,input).await }
    /// Call with every optional input absent.
    pub async fn exchange_jwt_token_default(&self) -> std::result::Result<operations::exchange_jwt_token::ExchangeJwtTokenSuccess,operations::exchange_jwt_token::ExchangeJwtTokenError> { self.exchange_jwt_token(operations::exchange_jwt_token::ExchangeJwtToken::new()).await }
    /// DELETE /butler. See [`operations::stop_tasks::stop_tasks`].
    pub async fn stop_tasks(&self,input:operations::stop_tasks::StopTasks) -> std::result::Result<operations::stop_tasks::StopTasksSuccess,operations::stop_tasks::StopTasksError> { operations::stop_tasks::stop_tasks(self,input).await }
    /// Call with every optional input absent.
    pub async fn stop_tasks_default(&self) -> std::result::Result<operations::stop_tasks::StopTasksSuccess,operations::stop_tasks::StopTasksError> { self.stop_tasks(operations::stop_tasks::StopTasks::new()).await }
    /// GET /butler. See [`operations::get_tasks::get_tasks`].
    pub async fn get_tasks(&self,input:operations::get_tasks::GetTasks) -> std::result::Result<operations::get_tasks::GetTasksSuccess,operations::get_tasks::GetTasksError> { operations::get_tasks::get_tasks(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_tasks_default(&self) -> std::result::Result<operations::get_tasks::GetTasksSuccess,operations::get_tasks::GetTasksError> { self.get_tasks(operations::get_tasks::GetTasks::new()).await }
    /// POST /butler. See [`operations::start_tasks::start_tasks`].
    pub async fn start_tasks(&self,input:operations::start_tasks::StartTasks) -> std::result::Result<operations::start_tasks::StartTasksSuccess,operations::start_tasks::StartTasksError> { operations::start_tasks::start_tasks(self,input).await }
    /// Call with every optional input absent.
    pub async fn start_tasks_default(&self) -> std::result::Result<operations::start_tasks::StartTasksSuccess,operations::start_tasks::StartTasksError> { self.start_tasks(operations::start_tasks::StartTasks::new()).await }
    /// DELETE /butler/{butlerTask}. See [`operations::stop_task::stop_task`].
    pub async fn stop_task(&self,input:operations::stop_task::StopTask) -> std::result::Result<operations::stop_task::StopTaskSuccess,operations::stop_task::StopTaskError> { operations::stop_task::stop_task(self,input).await }
    /// POST /butler/{butlerTask}. See [`operations::start_task::start_task`].
    pub async fn start_task(&self,input:operations::start_task::StartTask) -> std::result::Result<operations::start_task::StartTaskSuccess,operations::start_task::StartTaskError> { operations::start_task::start_task(self,input).await }
    /// GET /claim/token.json. See [`operations::get_claim_token::get_claim_token`].
    pub async fn get_claim_token(&self,input:operations::get_claim_token::GetClaimToken) -> std::result::Result<operations::get_claim_token::GetClaimTokenSuccess,operations::get_claim_token::GetClaimTokenError> { operations::get_claim_token::get_claim_token(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_claim_token_default(&self) -> std::result::Result<operations::get_claim_token::GetClaimTokenSuccess,operations::get_claim_token::GetClaimTokenError> { self.get_claim_token(operations::get_claim_token::GetClaimToken::new()).await }
    /// GET /clients. See [`operations::get_clients::get_clients`].
    pub async fn get_clients(&self,input:operations::get_clients::GetClients) -> std::result::Result<operations::get_clients::GetClientsSuccess,operations::get_clients::GetClientsError> { operations::get_clients::get_clients(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_clients_default(&self) -> std::result::Result<operations::get_clients::GetClientsSuccess,operations::get_clients::GetClientsError> { self.get_clients(operations::get_clients::GetClients::new()).await }
    /// GET /cloud_server. See [`operations::get_cloud_server::get_cloud_server`].
    pub async fn get_cloud_server(&self,input:operations::get_cloud_server::GetCloudServer) -> std::result::Result<operations::get_cloud_server::GetCloudServerSuccess,operations::get_cloud_server::GetCloudServerError> { operations::get_cloud_server::get_cloud_server(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_cloud_server_default(&self) -> std::result::Result<operations::get_cloud_server::GetCloudServerSuccess,operations::get_cloud_server::GetCloudServerError> { self.get_cloud_server(operations::get_cloud_server::GetCloudServer::new()).await }
    /// GET /devices. See [`operations::get_system_devices::get_system_devices`].
    pub async fn get_system_devices(&self,input:operations::get_system_devices::GetSystemDevices) -> std::result::Result<operations::get_system_devices::GetSystemDevicesSuccess,operations::get_system_devices::GetSystemDevicesError> { operations::get_system_devices::get_system_devices(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_system_devices_default(&self) -> std::result::Result<operations::get_system_devices::GetSystemDevicesSuccess,operations::get_system_devices::GetSystemDevicesError> { self.get_system_devices(operations::get_system_devices::GetSystemDevices::new()).await }
    /// GET /diagnostics/databases. See [`operations::download_database_diagnostics::download_database_diagnostics`].
    pub async fn download_database_diagnostics(&self,input:operations::download_database_diagnostics::DownloadDatabaseDiagnostics) -> std::result::Result<operations::download_database_diagnostics::DownloadDatabaseDiagnosticsSuccess,operations::download_database_diagnostics::DownloadDatabaseDiagnosticsError> { operations::download_database_diagnostics::download_database_diagnostics(self,input).await }
    /// Call with every optional input absent.
    pub async fn download_database_diagnostics_default(&self) -> std::result::Result<operations::download_database_diagnostics::DownloadDatabaseDiagnosticsSuccess,operations::download_database_diagnostics::DownloadDatabaseDiagnosticsError> { self.download_database_diagnostics(operations::download_database_diagnostics::DownloadDatabaseDiagnostics::new()).await }
    /// GET /diagnostics/logs. See [`operations::download_log_bundle::download_log_bundle`].
    pub async fn download_log_bundle(&self,input:operations::download_log_bundle::DownloadLogBundle) -> std::result::Result<operations::download_log_bundle::DownloadLogBundleSuccess,operations::download_log_bundle::DownloadLogBundleError> { operations::download_log_bundle::download_log_bundle(self,input).await }
    /// Call with every optional input absent.
    pub async fn download_log_bundle_default(&self) -> std::result::Result<operations::download_log_bundle::DownloadLogBundleSuccess,operations::download_log_bundle::DownloadLogBundleError> { self.download_log_bundle(operations::download_log_bundle::DownloadLogBundle::new()).await }
    /// POST /downloadQueue. See [`operations::create_download_queue::create_download_queue`].
    pub async fn create_download_queue(&self,input:operations::create_download_queue::CreateDownloadQueue) -> std::result::Result<operations::create_download_queue::CreateDownloadQueueSuccess,operations::create_download_queue::CreateDownloadQueueError> { operations::create_download_queue::create_download_queue(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_download_queue_default(&self) -> std::result::Result<operations::create_download_queue::CreateDownloadQueueSuccess,operations::create_download_queue::CreateDownloadQueueError> { self.create_download_queue(operations::create_download_queue::CreateDownloadQueue::new()).await }
    /// GET /downloadQueue/{queueId}. See [`operations::get_download_queue::get_download_queue`].
    pub async fn get_download_queue(&self,input:operations::get_download_queue::GetDownloadQueue) -> std::result::Result<operations::get_download_queue::GetDownloadQueueSuccess,operations::get_download_queue::GetDownloadQueueError> { operations::get_download_queue::get_download_queue(self,input).await }
    /// POST /downloadQueue/{queueId}/add. See [`operations::add_download_queue_items::add_download_queue_items`].
    pub async fn add_download_queue_items(&self,input:operations::add_download_queue_items::AddDownloadQueueItems) -> std::result::Result<operations::add_download_queue_items::AddDownloadQueueItemsSuccess,operations::add_download_queue_items::AddDownloadQueueItemsError> { operations::add_download_queue_items::add_download_queue_items(self,input).await }
    /// GET /downloadQueue/{queueId}/items. See [`operations::list_download_queue_items::list_download_queue_items`].
    pub async fn list_download_queue_items(&self,input:operations::list_download_queue_items::ListDownloadQueueItems) -> std::result::Result<operations::list_download_queue_items::ListDownloadQueueItemsSuccess,operations::list_download_queue_items::ListDownloadQueueItemsError> { operations::list_download_queue_items::list_download_queue_items(self,input).await }
    /// DELETE /downloadQueue/{queueId}/items/{itemId}. See [`operations::remove_download_queue_items::remove_download_queue_items`].
    pub async fn remove_download_queue_items(&self,input:operations::remove_download_queue_items::RemoveDownloadQueueItems) -> std::result::Result<operations::remove_download_queue_items::RemoveDownloadQueueItemsSuccess,operations::remove_download_queue_items::RemoveDownloadQueueItemsError> { operations::remove_download_queue_items::remove_download_queue_items(self,input).await }
    /// GET /downloadQueue/{queueId}/items/{itemId}. See [`operations::get_download_queue_items::get_download_queue_items`].
    pub async fn get_download_queue_items(&self,input:operations::get_download_queue_items::GetDownloadQueueItems) -> std::result::Result<operations::get_download_queue_items::GetDownloadQueueItemsSuccess,operations::get_download_queue_items::GetDownloadQueueItemsError> { operations::get_download_queue_items::get_download_queue_items(self,input).await }
    /// POST /downloadQueue/{queueId}/items/{itemId}/restart. See [`operations::restart_processing_download_queue_items::restart_processing_download_queue_items`].
    pub async fn restart_processing_download_queue_items(&self,input:operations::restart_processing_download_queue_items::RestartProcessingDownloadQueueItems) -> std::result::Result<operations::restart_processing_download_queue_items::RestartProcessingDownloadQueueItemsSuccess,operations::restart_processing_download_queue_items::RestartProcessingDownloadQueueItemsError> { operations::restart_processing_download_queue_items::restart_processing_download_queue_items(self,input).await }
    /// GET /downloadQueue/{queueId}/item/{itemId}/decision. See [`operations::get_item_decision::get_item_decision`].
    pub async fn get_item_decision(&self,input:operations::get_item_decision::GetItemDecision) -> std::result::Result<operations::get_item_decision::GetItemDecisionSuccess,operations::get_item_decision::GetItemDecisionError> { operations::get_item_decision::get_item_decision(self,input).await }
    /// GET /downloadQueue/{queueId}/item/{itemId}/media. See [`operations::get_download_queue_media::get_download_queue_media`].
    pub async fn get_download_queue_media(&self,input:operations::get_download_queue_media::GetDownloadQueueMedia) -> std::result::Result<operations::get_download_queue_media::GetDownloadQueueMediaSuccess,operations::get_download_queue_media::GetDownloadQueueMediaError> { operations::get_download_queue_media::get_download_queue_media(self,input).await }
    /// GET /downloads/{channel}.json. See [`operations::get_plex_downloads::get_plex_downloads`].
    pub async fn get_plex_downloads(&self,input:operations::get_plex_downloads::GetPlexDownloads) -> std::result::Result<operations::get_plex_downloads::GetPlexDownloadsSuccess,operations::get_plex_downloads::GetPlexDownloadsError> { operations::get_plex_downloads::get_plex_downloads(self,input).await }
    /// GET /features. See [`operations::get_features::get_features`].
    pub async fn get_features(&self,input:operations::get_features::GetFeatures) -> std::result::Result<operations::get_features::GetFeaturesSuccess,operations::get_features::GetFeaturesError> { operations::get_features::get_features(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_features_default(&self) -> std::result::Result<operations::get_features::GetFeaturesSuccess,operations::get_features::GetFeaturesError> { self.get_features(operations::get_features::GetFeatures::new()).await }
    /// GET /friends. See [`operations::get_friends::get_friends`].
    pub async fn get_friends(&self,input:operations::get_friends::GetFriends) -> std::result::Result<operations::get_friends::GetFriendsSuccess,operations::get_friends::GetFriendsError> { operations::get_friends::get_friends(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_friends_default(&self) -> std::result::Result<operations::get_friends::GetFriendsSuccess,operations::get_friends::GetFriendsError> { self.get_friends(operations::get_friends::GetFriends::new()).await }
    /// GET /geoip. See [`operations::get_geo_ip::get_geo_ip`].
    pub async fn get_geo_ip(&self,input:operations::get_geo_ip::GetGeoIp) -> std::result::Result<operations::get_geo_ip::GetGeoIpSuccess,operations::get_geo_ip::GetGeoIpError> { operations::get_geo_ip::get_geo_ip(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_geo_ip_default(&self) -> std::result::Result<operations::get_geo_ip::GetGeoIpSuccess,operations::get_geo_ip::GetGeoIpError> { self.get_geo_ip(operations::get_geo_ip::GetGeoIp::new()).await }
    /// GET /home. See [`operations::get_home::get_home`].
    pub async fn get_home(&self,input:operations::get_home::GetHome) -> std::result::Result<operations::get_home::GetHomeSuccess,operations::get_home::GetHomeError> { operations::get_home::get_home(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_home_default(&self) -> std::result::Result<operations::get_home::GetHomeSuccess,operations::get_home::GetHomeError> { self.get_home(operations::get_home::GetHome::new()).await }
    /// GET /home/users. See [`operations::get_home_users::get_home_users`].
    pub async fn get_home_users(&self,input:operations::get_home_users::GetHomeUsers) -> std::result::Result<operations::get_home_users::GetHomeUsersSuccess,operations::get_home_users::GetHomeUsersError> { operations::get_home_users::get_home_users(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_home_users_default(&self) -> std::result::Result<operations::get_home_users::GetHomeUsersSuccess,operations::get_home_users::GetHomeUsersError> { self.get_home_users(operations::get_home_users::GetHomeUsers::new()).await }
    /// POST /home/users. See [`operations::create_home_user::create_home_user`].
    pub async fn create_home_user(&self,input:operations::create_home_user::CreateHomeUser) -> std::result::Result<operations::create_home_user::CreateHomeUserSuccess,operations::create_home_user::CreateHomeUserError> { operations::create_home_user::create_home_user(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_home_user_default(&self) -> std::result::Result<operations::create_home_user::CreateHomeUserSuccess,operations::create_home_user::CreateHomeUserError> { self.create_home_user(operations::create_home_user::CreateHomeUser::new()).await }
    /// PUT /home/users/restricted/{userId}. See [`operations::update_restricted_user::update_restricted_user`].
    pub async fn update_restricted_user(&self,input:operations::update_restricted_user::UpdateRestrictedUser) -> std::result::Result<operations::update_restricted_user::UpdateRestrictedUserSuccess,operations::update_restricted_user::UpdateRestrictedUserError> { operations::update_restricted_user::update_restricted_user(self,input).await }
    /// POST /home/users/{id}/switch. See [`operations::switch_home_user::switch_home_user`].
    pub async fn switch_home_user(&self,input:operations::switch_home_user::SwitchHomeUser) -> std::result::Result<operations::switch_home_user::SwitchHomeUserSuccess,operations::switch_home_user::SwitchHomeUserError> { operations::switch_home_user::switch_home_user(self,input).await }
    /// DELETE /home/users/{userId}. See [`operations::delete_home_user::delete_home_user`].
    pub async fn delete_home_user(&self,input:operations::delete_home_user::DeleteHomeUser) -> std::result::Result<operations::delete_home_user::DeleteHomeUserSuccess,operations::delete_home_user::DeleteHomeUserError> { operations::delete_home_user::delete_home_user(self,input).await }
    /// PUT /home/users/{userId}. See [`operations::update_home_user::update_home_user`].
    pub async fn update_home_user(&self,input:operations::update_home_user::UpdateHomeUser) -> std::result::Result<operations::update_home_user::UpdateHomeUserSuccess,operations::update_home_user::UpdateHomeUserError> { operations::update_home_user::update_home_user(self,input).await }
    /// GET /hubs. See [`operations::get_all_hubs::get_all_hubs`].
    pub async fn get_all_hubs(&self,input:operations::get_all_hubs::GetAllHubs) -> std::result::Result<operations::get_all_hubs::GetAllHubsSuccess,operations::get_all_hubs::GetAllHubsError> { operations::get_all_hubs::get_all_hubs(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_all_hubs_default(&self) -> std::result::Result<operations::get_all_hubs::GetAllHubsSuccess,operations::get_all_hubs::GetAllHubsError> { self.get_all_hubs(operations::get_all_hubs::GetAllHubs::new()).await }
    /// GET /hubs/continueWatching. See [`operations::get_continue_watching::get_continue_watching`].
    pub async fn get_continue_watching(&self,input:operations::get_continue_watching::GetContinueWatching) -> std::result::Result<operations::get_continue_watching::GetContinueWatchingSuccess,operations::get_continue_watching::GetContinueWatchingError> { operations::get_continue_watching::get_continue_watching(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_continue_watching_default(&self) -> std::result::Result<operations::get_continue_watching::GetContinueWatchingSuccess,operations::get_continue_watching::GetContinueWatchingError> { self.get_continue_watching(operations::get_continue_watching::GetContinueWatching::new()).await }
    /// GET /hubs/continueWatching/items. See [`operations::get_continue_watching_items::get_continue_watching_items`].
    pub async fn get_continue_watching_items(&self,input:operations::get_continue_watching_items::GetContinueWatchingItems) -> std::result::Result<operations::get_continue_watching_items::GetContinueWatchingItemsSuccess,operations::get_continue_watching_items::GetContinueWatchingItemsError> { operations::get_continue_watching_items::get_continue_watching_items(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_continue_watching_items_default(&self) -> std::result::Result<operations::get_continue_watching_items::GetContinueWatchingItemsSuccess,operations::get_continue_watching_items::GetContinueWatchingItemsError> { self.get_continue_watching_items(operations::get_continue_watching_items::GetContinueWatchingItems::new()).await }
    /// GET /hubs/home/recentlyAdded. See [`operations::get_home_recently_added::get_home_recently_added`].
    pub async fn get_home_recently_added(&self,input:operations::get_home_recently_added::GetHomeRecentlyAdded) -> std::result::Result<operations::get_home_recently_added::GetHomeRecentlyAddedSuccess,operations::get_home_recently_added::GetHomeRecentlyAddedError> { operations::get_home_recently_added::get_home_recently_added(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_home_recently_added_default(&self) -> std::result::Result<operations::get_home_recently_added::GetHomeRecentlyAddedSuccess,operations::get_home_recently_added::GetHomeRecentlyAddedError> { self.get_home_recently_added(operations::get_home_recently_added::GetHomeRecentlyAdded::new()).await }
    /// GET /hubs/items. See [`operations::get_hub_items::get_hub_items`].
    pub async fn get_hub_items(&self,input:operations::get_hub_items::GetHubItems) -> std::result::Result<operations::get_hub_items::GetHubItemsSuccess,operations::get_hub_items::GetHubItemsError> { operations::get_hub_items::get_hub_items(self,input).await }
    /// GET /hubs/metadata/{metadataId}. See [`operations::get_metadata_hubs::get_metadata_hubs`].
    pub async fn get_metadata_hubs(&self,input:operations::get_metadata_hubs::GetMetadataHubs) -> std::result::Result<operations::get_metadata_hubs::GetMetadataHubsSuccess,operations::get_metadata_hubs::GetMetadataHubsError> { operations::get_metadata_hubs::get_metadata_hubs(self,input).await }
    /// GET /hubs/metadata/{metadataId}/postplay. See [`operations::get_postplay_hubs::get_postplay_hubs`].
    pub async fn get_postplay_hubs(&self,input:operations::get_postplay_hubs::GetPostplayHubs) -> std::result::Result<operations::get_postplay_hubs::GetPostplayHubsSuccess,operations::get_postplay_hubs::GetPostplayHubsError> { operations::get_postplay_hubs::get_postplay_hubs(self,input).await }
    /// GET /hubs/metadata/{metadataId}/related. See [`operations::get_related_hubs::get_related_hubs`].
    pub async fn get_related_hubs(&self,input:operations::get_related_hubs::GetRelatedHubs) -> std::result::Result<operations::get_related_hubs::GetRelatedHubsSuccess,operations::get_related_hubs::GetRelatedHubsError> { operations::get_related_hubs::get_related_hubs(self,input).await }
    /// GET /hubs/promoted. See [`operations::get_promoted_hubs::get_promoted_hubs`].
    pub async fn get_promoted_hubs(&self,input:operations::get_promoted_hubs::GetPromotedHubs) -> std::result::Result<operations::get_promoted_hubs::GetPromotedHubsSuccess,operations::get_promoted_hubs::GetPromotedHubsError> { operations::get_promoted_hubs::get_promoted_hubs(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_promoted_hubs_default(&self) -> std::result::Result<operations::get_promoted_hubs::GetPromotedHubsSuccess,operations::get_promoted_hubs::GetPromotedHubsError> { self.get_promoted_hubs(operations::get_promoted_hubs::GetPromotedHubs::new()).await }
    /// GET /hubs/search. See [`operations::search_hubs::search_hubs`].
    pub async fn search_hubs(&self,input:operations::search_hubs::SearchHubs) -> std::result::Result<operations::search_hubs::SearchHubsSuccess,operations::search_hubs::SearchHubsError> { operations::search_hubs::search_hubs(self,input).await }
    /// GET /hubs/search/voice. See [`operations::voice_search_hubs::voice_search_hubs`].
    pub async fn voice_search_hubs(&self,input:operations::voice_search_hubs::VoiceSearchHubs) -> std::result::Result<operations::voice_search_hubs::VoiceSearchHubsSuccess,operations::voice_search_hubs::VoiceSearchHubsError> { operations::voice_search_hubs::voice_search_hubs(self,input).await }
    /// GET /hubs/sections/{sectionId}. See [`operations::get_section_hubs::get_section_hubs`].
    pub async fn get_section_hubs(&self,input:operations::get_section_hubs::GetSectionHubs) -> std::result::Result<operations::get_section_hubs::GetSectionHubsSuccess,operations::get_section_hubs::GetSectionHubsError> { operations::get_section_hubs::get_section_hubs(self,input).await }
    /// DELETE /hubs/sections/{sectionId}/manage. See [`operations::reset_section_defaults::reset_section_defaults`].
    pub async fn reset_section_defaults(&self,input:operations::reset_section_defaults::ResetSectionDefaults) -> std::result::Result<operations::reset_section_defaults::ResetSectionDefaultsSuccess,operations::reset_section_defaults::ResetSectionDefaultsError> { operations::reset_section_defaults::reset_section_defaults(self,input).await }
    /// GET /hubs/sections/{sectionId}/manage. See [`operations::list_hubs::list_hubs`].
    pub async fn list_hubs(&self,input:operations::list_hubs::ListHubs) -> std::result::Result<operations::list_hubs::ListHubsSuccess,operations::list_hubs::ListHubsError> { operations::list_hubs::list_hubs(self,input).await }
    /// POST /hubs/sections/{sectionId}/manage. See [`operations::create_custom_hub::create_custom_hub`].
    pub async fn create_custom_hub(&self,input:operations::create_custom_hub::CreateCustomHub) -> std::result::Result<operations::create_custom_hub::CreateCustomHubSuccess,operations::create_custom_hub::CreateCustomHubError> { operations::create_custom_hub::create_custom_hub(self,input).await }
    /// PUT /hubs/sections/{sectionId}/manage/move. See [`operations::move_hub::move_hub`].
    pub async fn move_hub(&self,input:operations::move_hub::MoveHub) -> std::result::Result<operations::move_hub::MoveHubSuccess,operations::move_hub::MoveHubError> { operations::move_hub::move_hub(self,input).await }
    /// DELETE /hubs/sections/{sectionId}/manage/{identifier}. See [`operations::delete_custom_hub::delete_custom_hub`].
    pub async fn delete_custom_hub(&self,input:operations::delete_custom_hub::DeleteCustomHub) -> std::result::Result<operations::delete_custom_hub::DeleteCustomHubSuccess,operations::delete_custom_hub::DeleteCustomHubError> { operations::delete_custom_hub::delete_custom_hub(self,input).await }
    /// PUT /hubs/sections/{sectionId}/manage/{identifier}. See [`operations::update_hub_visibility::update_hub_visibility`].
    pub async fn update_hub_visibility(&self,input:operations::update_hub_visibility::UpdateHubVisibility) -> std::result::Result<operations::update_hub_visibility::UpdateHubVisibilitySuccess,operations::update_hub_visibility::UpdateHubVisibilityError> { operations::update_hub_visibility::update_hub_visibility(self,input).await }
    /// GET /identity. See [`operations::get_identity::get_identity`].
    pub async fn get_identity(&self,input:operations::get_identity::GetIdentity) -> std::result::Result<operations::get_identity::GetIdentitySuccess,operations::get_identity::GetIdentityError> { operations::get_identity::get_identity(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_identity_default(&self) -> std::result::Result<operations::get_identity::GetIdentitySuccess,operations::get_identity::GetIdentityError> { self.get_identity(operations::get_identity::GetIdentity::new()).await }
    /// GET /ip. See [`operations::get_ip::get_ip`].
    pub async fn get_ip(&self,input:operations::get_ip::GetIp) -> std::result::Result<operations::get_ip::GetIpSuccess,operations::get_ip::GetIpError> { operations::get_ip::get_ip(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_ip_default(&self) -> std::result::Result<operations::get_ip::GetIpSuccess,operations::get_ip::GetIpError> { self.get_ip(operations::get_ip::GetIp::new()).await }
    /// GET /library. See [`operations::get_root_library::get_root_library`].
    pub async fn get_root_library(&self,input:operations::get_root_library::GetRootLibrary) -> std::result::Result<operations::get_root_library::GetRootLibrarySuccess,operations::get_root_library::GetRootLibraryError> { operations::get_root_library::get_root_library(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_root_library_default(&self) -> std::result::Result<operations::get_root_library::GetRootLibrarySuccess,operations::get_root_library::GetRootLibraryError> { self.get_root_library(operations::get_root_library::GetRootLibrary::new()).await }
    /// GET /library/all. See [`operations::get_library_items::get_library_items`].
    pub async fn get_library_items(&self,input:operations::get_library_items::GetLibraryItems) -> std::result::Result<operations::get_library_items::GetLibraryItemsSuccess,operations::get_library_items::GetLibraryItemsError> { operations::get_library_items::get_library_items(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_library_items_default(&self) -> std::result::Result<operations::get_library_items::GetLibraryItemsSuccess,operations::get_library_items::GetLibraryItemsError> { self.get_library_items(operations::get_library_items::GetLibraryItems::new()).await }
    /// DELETE /library/caches. See [`operations::delete_caches::delete_caches`].
    pub async fn delete_caches(&self,input:operations::delete_caches::DeleteCaches) -> std::result::Result<operations::delete_caches::DeleteCachesSuccess,operations::delete_caches::DeleteCachesError> { operations::delete_caches::delete_caches(self,input).await }
    /// Call with every optional input absent.
    pub async fn delete_caches_default(&self) -> std::result::Result<operations::delete_caches::DeleteCachesSuccess,operations::delete_caches::DeleteCachesError> { self.delete_caches(operations::delete_caches::DeleteCaches::new()).await }
    /// PUT /library/clean/bundles. See [`operations::clean_bundles::clean_bundles`].
    pub async fn clean_bundles(&self,input:operations::clean_bundles::CleanBundles) -> std::result::Result<operations::clean_bundles::CleanBundlesSuccess,operations::clean_bundles::CleanBundlesError> { operations::clean_bundles::clean_bundles(self,input).await }
    /// Call with every optional input absent.
    pub async fn clean_bundles_default(&self) -> std::result::Result<operations::clean_bundles::CleanBundlesSuccess,operations::clean_bundles::CleanBundlesError> { self.clean_bundles(operations::clean_bundles::CleanBundles::new()).await }
    /// POST /library/collections. See [`operations::create_collection::create_collection`].
    pub async fn create_collection(&self,input:operations::create_collection::CreateCollection) -> std::result::Result<operations::create_collection::CreateCollectionSuccess,operations::create_collection::CreateCollectionError> { operations::create_collection::create_collection(self,input).await }
    /// GET /library/collections/{collectionId}/composite/{updatedAt}. See [`operations::get_collection_image::get_collection_image`].
    pub async fn get_collection_image(&self,input:operations::get_collection_image::GetCollectionImage) -> std::result::Result<operations::get_collection_image::GetCollectionImageSuccess,operations::get_collection_image::GetCollectionImageError> { operations::get_collection_image::get_collection_image(self,input).await }
    /// GET /library/collections/{collectionId}/items. See [`operations::get_collection_items::get_collection_items`].
    pub async fn get_collection_items(&self,input:operations::get_collection_items::GetCollectionItems) -> std::result::Result<operations::get_collection_items::GetCollectionItemsSuccess,operations::get_collection_items::GetCollectionItemsError> { operations::get_collection_items::get_collection_items(self,input).await }
    /// PUT /library/collections/{collectionId}/items. See [`operations::add_collection_items::add_collection_items`].
    pub async fn add_collection_items(&self,input:operations::add_collection_items::AddCollectionItems) -> std::result::Result<operations::add_collection_items::AddCollectionItemsSuccess,operations::add_collection_items::AddCollectionItemsError> { operations::add_collection_items::add_collection_items(self,input).await }
    /// PUT /library/collections/{collectionId}/items/{itemId}. See [`operations::update_collection_item::update_collection_item`].
    pub async fn update_collection_item(&self,input:operations::update_collection_item::UpdateCollectionItem) -> std::result::Result<operations::update_collection_item::UpdateCollectionItemSuccess,operations::update_collection_item::UpdateCollectionItemError> { operations::update_collection_item::update_collection_item(self,input).await }
    /// PUT /library/collections/{collectionId}/items/{itemId}/move. See [`operations::move_collection_item::move_collection_item`].
    pub async fn move_collection_item(&self,input:operations::move_collection_item::MoveCollectionItem) -> std::result::Result<operations::move_collection_item::MoveCollectionItemSuccess,operations::move_collection_item::MoveCollectionItemError> { operations::move_collection_item::move_collection_item(self,input).await }
    /// POST /library/file. See [`operations::ingest_transient_item::ingest_transient_item`].
    pub async fn ingest_transient_item(&self,input:operations::ingest_transient_item::IngestTransientItem) -> std::result::Result<operations::ingest_transient_item::IngestTransientItemSuccess,operations::ingest_transient_item::IngestTransientItemError> { operations::ingest_transient_item::ingest_transient_item(self,input).await }
    /// Call with every optional input absent.
    pub async fn ingest_transient_item_default(&self) -> std::result::Result<operations::ingest_transient_item::IngestTransientItemSuccess,operations::ingest_transient_item::IngestTransientItemError> { self.ingest_transient_item(operations::ingest_transient_item::IngestTransientItem::new()).await }
    /// GET /library/matches. See [`operations::get_library_matches::get_library_matches`].
    pub async fn get_library_matches(&self,input:operations::get_library_matches::GetLibraryMatches) -> std::result::Result<operations::get_library_matches::GetLibraryMatchesSuccess,operations::get_library_matches::GetLibraryMatchesError> { operations::get_library_matches::get_library_matches(self,input).await }
    /// GET /library/media/{mediaId}/chapterImages/{chapter}. See [`operations::get_chapter_image::get_chapter_image`].
    pub async fn get_chapter_image(&self,input:operations::get_chapter_image::GetChapterImage) -> std::result::Result<operations::get_chapter_image::GetChapterImageSuccess,operations::get_chapter_image::GetChapterImageError> { operations::get_chapter_image::get_chapter_image(self,input).await }
    /// GET /library/metadata/augmentations/{augmentationId}. See [`operations::get_augmentation_status::get_augmentation_status`].
    pub async fn get_augmentation_status(&self,input:operations::get_augmentation_status::GetAugmentationStatus) -> std::result::Result<operations::get_augmentation_status::GetAugmentationStatusSuccess,operations::get_augmentation_status::GetAugmentationStatusError> { operations::get_augmentation_status::get_augmentation_status(self,input).await }
    /// DELETE /library/metadata/{ids}. See [`operations::delete_metadata_item::delete_metadata_item`].
    pub async fn delete_metadata_item(&self,input:operations::delete_metadata_item::DeleteMetadataItem) -> std::result::Result<operations::delete_metadata_item::DeleteMetadataItemSuccess,operations::delete_metadata_item::DeleteMetadataItemError> { operations::delete_metadata_item::delete_metadata_item(self,input).await }
    /// GET /library/metadata/{ids}. See [`operations::get_metadata_item::get_metadata_item`].
    pub async fn get_metadata_item(&self,input:operations::get_metadata_item::GetMetadataItem) -> std::result::Result<operations::get_metadata_item::GetMetadataItemSuccess,operations::get_metadata_item::GetMetadataItemError> { operations::get_metadata_item::get_metadata_item(self,input).await }
    /// PUT /library/metadata/{ids}. See [`operations::edit_metadata_item::edit_metadata_item`].
    pub async fn edit_metadata_item(&self,input:operations::edit_metadata_item::EditMetadataItem) -> std::result::Result<operations::edit_metadata_item::EditMetadataItemSuccess,operations::edit_metadata_item::EditMetadataItemError> { operations::edit_metadata_item::edit_metadata_item(self,input).await }
    /// PUT /library/metadata/{ids}/addetect. See [`operations::detect_ads::detect_ads`].
    pub async fn detect_ads(&self,input:operations::detect_ads::DetectAds) -> std::result::Result<operations::detect_ads::DetectAdsSuccess,operations::detect_ads::DetectAdsError> { operations::detect_ads::detect_ads(self,input).await }
    /// GET /library/metadata/{ids}/allLeaves. See [`operations::get_all_item_leaves::get_all_item_leaves`].
    pub async fn get_all_item_leaves(&self,input:operations::get_all_item_leaves::GetAllItemLeaves) -> std::result::Result<operations::get_all_item_leaves::GetAllItemLeavesSuccess,operations::get_all_item_leaves::GetAllItemLeavesError> { operations::get_all_item_leaves::get_all_item_leaves(self,input).await }
    /// PUT /library/metadata/{ids}/analyze. See [`operations::analyze_metadata::analyze_metadata`].
    pub async fn analyze_metadata(&self,input:operations::analyze_metadata::AnalyzeMetadata) -> std::result::Result<operations::analyze_metadata::AnalyzeMetadataSuccess,operations::analyze_metadata::AnalyzeMetadataError> { operations::analyze_metadata::analyze_metadata(self,input).await }
    /// PUT /library/metadata/{ids}/chapterThumbs. See [`operations::generate_thumbs::generate_thumbs`].
    pub async fn generate_thumbs(&self,input:operations::generate_thumbs::GenerateThumbs) -> std::result::Result<operations::generate_thumbs::GenerateThumbsSuccess,operations::generate_thumbs::GenerateThumbsError> { operations::generate_thumbs::generate_thumbs(self,input).await }
    /// PUT /library/metadata/{ids}/credits. See [`operations::detect_credits::detect_credits`].
    pub async fn detect_credits(&self,input:operations::detect_credits::DetectCredits) -> std::result::Result<operations::detect_credits::DetectCreditsSuccess,operations::detect_credits::DetectCreditsError> { operations::detect_credits::detect_credits(self,input).await }
    /// GET /library/metadata/{ids}/extras. See [`operations::get_extras::get_extras`].
    pub async fn get_extras(&self,input:operations::get_extras::GetExtras) -> std::result::Result<operations::get_extras::GetExtrasSuccess,operations::get_extras::GetExtrasError> { operations::get_extras::get_extras(self,input).await }
    /// POST /library/metadata/{ids}/extras. See [`operations::add_extras::add_extras`].
    pub async fn add_extras(&self,input:operations::add_extras::AddExtras) -> std::result::Result<operations::add_extras::AddExtrasSuccess,operations::add_extras::AddExtrasError> { operations::add_extras::add_extras(self,input).await }
    /// GET /library/metadata/{ids}/file. See [`operations::get_file::get_file`].
    pub async fn get_file(&self,input:operations::get_file::GetFile) -> std::result::Result<operations::get_file::GetFileSuccess,operations::get_file::GetFileError> { operations::get_file::get_file(self,input).await }
    /// PUT /library/metadata/{ids}/index. See [`operations::start_bif_generation::start_bif_generation`].
    pub async fn start_bif_generation(&self,input:operations::start_bif_generation::StartBifGeneration) -> std::result::Result<operations::start_bif_generation::StartBifGenerationSuccess,operations::start_bif_generation::StartBifGenerationError> { operations::start_bif_generation::start_bif_generation(self,input).await }
    /// PUT /library/metadata/{ids}/intro. See [`operations::detect_intros::detect_intros`].
    pub async fn detect_intros(&self,input:operations::detect_intros::DetectIntros) -> std::result::Result<operations::detect_intros::DetectIntrosSuccess,operations::detect_intros::DetectIntrosError> { operations::detect_intros::detect_intros(self,input).await }
    /// POST /library/metadata/{ids}/marker. See [`operations::create_marker::create_marker`].
    pub async fn create_marker(&self,input:operations::create_marker::CreateMarker) -> std::result::Result<operations::create_marker::CreateMarkerSuccess,operations::create_marker::CreateMarkerError> { operations::create_marker::create_marker(self,input).await }
    /// DELETE /library/metadata/{ids}/marker/{marker}. See [`operations::delete_marker::delete_marker`].
    pub async fn delete_marker(&self,input:operations::delete_marker::DeleteMarker) -> std::result::Result<operations::delete_marker::DeleteMarkerSuccess,operations::delete_marker::DeleteMarkerError> { operations::delete_marker::delete_marker(self,input).await }
    /// PUT /library/metadata/{ids}/marker/{marker}. See [`operations::edit_marker::edit_marker`].
    pub async fn edit_marker(&self,input:operations::edit_marker::EditMarker) -> std::result::Result<operations::edit_marker::EditMarkerSuccess,operations::edit_marker::EditMarkerError> { operations::edit_marker::edit_marker(self,input).await }
    /// PUT /library/metadata/{ids}/match. See [`operations::match_item::match_item`].
    pub async fn match_item(&self,input:operations::match_item::MatchItem) -> std::result::Result<operations::match_item::MatchItemSuccess,operations::match_item::MatchItemError> { operations::match_item::match_item(self,input).await }
    /// PUT /library/metadata/{ids}/matches. See [`operations::list_matches::list_matches`].
    pub async fn list_matches(&self,input:operations::list_matches::ListMatches) -> std::result::Result<operations::list_matches::ListMatchesSuccess,operations::list_matches::ListMatchesError> { operations::list_matches::list_matches(self,input).await }
    /// DELETE /library/metadata/{ids}/media/{mediaItem}. See [`operations::delete_media_item::delete_media_item`].
    pub async fn delete_media_item(&self,input:operations::delete_media_item::DeleteMediaItem) -> std::result::Result<operations::delete_media_item::DeleteMediaItemSuccess,operations::delete_media_item::DeleteMediaItemError> { operations::delete_media_item::delete_media_item(self,input).await }
    /// PUT /library/metadata/{ids}/merge. See [`operations::merge_items::merge_items`].
    pub async fn merge_items(&self,input:operations::merge_items::MergeItems) -> std::result::Result<operations::merge_items::MergeItemsSuccess,operations::merge_items::MergeItemsError> { operations::merge_items::merge_items(self,input).await }
    /// PUT /library/metadata/{ids}/prefs. See [`operations::set_item_preferences::set_item_preferences`].
    pub async fn set_item_preferences(&self,input:operations::set_item_preferences::SetItemPreferences) -> std::result::Result<operations::set_item_preferences::SetItemPreferencesSuccess,operations::set_item_preferences::SetItemPreferencesError> { operations::set_item_preferences::set_item_preferences(self,input).await }
    /// PUT /library/metadata/{ids}/refresh. See [`operations::refresh_items_metadata::refresh_items_metadata`].
    pub async fn refresh_items_metadata(&self,input:operations::refresh_items_metadata::RefreshItemsMetadata) -> std::result::Result<operations::refresh_items_metadata::RefreshItemsMetadataSuccess,operations::refresh_items_metadata::RefreshItemsMetadataError> { operations::refresh_items_metadata::refresh_items_metadata(self,input).await }
    /// GET /library/metadata/{ids}/related. See [`operations::get_related_items::get_related_items`].
    pub async fn get_related_items(&self,input:operations::get_related_items::GetRelatedItems) -> std::result::Result<operations::get_related_items::GetRelatedItemsSuccess,operations::get_related_items::GetRelatedItemsError> { operations::get_related_items::get_related_items(self,input).await }
    /// GET /library/metadata/{ids}/similar. See [`operations::list_similar::list_similar`].
    pub async fn list_similar(&self,input:operations::list_similar::ListSimilar) -> std::result::Result<operations::list_similar::ListSimilarSuccess,operations::list_similar::ListSimilarError> { operations::list_similar::list_similar(self,input).await }
    /// PUT /library/metadata/{ids}/split. See [`operations::split_item::split_item`].
    pub async fn split_item(&self,input:operations::split_item::SplitItem) -> std::result::Result<operations::split_item::SplitItemSuccess,operations::split_item::SplitItemError> { operations::split_item::split_item(self,input).await }
    /// GET /library/metadata/{ids}/subtitles. See [`operations::get_subtitles::get_subtitles`].
    pub async fn get_subtitles(&self,input:operations::get_subtitles::GetSubtitles) -> std::result::Result<operations::get_subtitles::GetSubtitlesSuccess,operations::get_subtitles::GetSubtitlesError> { operations::get_subtitles::get_subtitles(self,input).await }
    /// GET /library/metadata/{ids}/tree. See [`operations::get_item_tree::get_item_tree`].
    pub async fn get_item_tree(&self,input:operations::get_item_tree::GetItemTree) -> std::result::Result<operations::get_item_tree::GetItemTreeSuccess,operations::get_item_tree::GetItemTreeError> { operations::get_item_tree::get_item_tree(self,input).await }
    /// PUT /library/metadata/{ids}/unmatch. See [`operations::unmatch::unmatch`].
    pub async fn unmatch(&self,input:operations::unmatch::Unmatch) -> std::result::Result<operations::unmatch::UnmatchSuccess,operations::unmatch::UnmatchError> { operations::unmatch::unmatch(self,input).await }
    /// GET /library/metadata/{ids}/users/top. See [`operations::list_top_users::list_top_users`].
    pub async fn list_top_users(&self,input:operations::list_top_users::ListTopUsers) -> std::result::Result<operations::list_top_users::ListTopUsersSuccess,operations::list_top_users::ListTopUsersError> { operations::list_top_users::list_top_users(self,input).await }
    /// PUT /library/metadata/{ids}/voiceActivity. See [`operations::detect_voice_activity::detect_voice_activity`].
    pub async fn detect_voice_activity(&self,input:operations::detect_voice_activity::DetectVoiceActivity) -> std::result::Result<operations::detect_voice_activity::DetectVoiceActivitySuccess,operations::detect_voice_activity::DetectVoiceActivityError> { operations::detect_voice_activity::detect_voice_activity(self,input).await }
    /// POST /library/metadata/{ids}/{element}. See [`operations::set_item_artwork::set_item_artwork`].
    pub async fn set_item_artwork(&self,input:operations::set_item_artwork::SetItemArtwork) -> std::result::Result<operations::set_item_artwork::SetItemArtworkSuccess,operations::set_item_artwork::SetItemArtworkError> { operations::set_item_artwork::set_item_artwork(self,input).await }
    /// PUT /library/metadata/{ids}/{element}. See [`operations::update_item_artwork::update_item_artwork`].
    pub async fn update_item_artwork(&self,input:operations::update_item_artwork::UpdateItemArtwork) -> std::result::Result<operations::update_item_artwork::UpdateItemArtworkSuccess,operations::update_item_artwork::UpdateItemArtworkError> { operations::update_item_artwork::update_item_artwork(self,input).await }
    /// GET /library/metadata/{ids}/{element}/{timestamp}. See [`operations::get_item_artwork::get_item_artwork`].
    pub async fn get_item_artwork(&self,input:operations::get_item_artwork::GetItemArtwork) -> std::result::Result<operations::get_item_artwork::GetItemArtworkSuccess,operations::get_item_artwork::GetItemArtworkError> { operations::get_item_artwork::get_item_artwork(self,input).await }
    /// POST /library/metadata/{id}/arts. See [`operations::upload_art::upload_art`].
    pub async fn upload_art(&self,input:operations::upload_art::UploadArt) -> std::result::Result<operations::upload_art::UploadArtSuccess,operations::upload_art::UploadArtError> { operations::upload_art::upload_art(self,input).await }
    /// GET /library/metadata/{id}/children. See [`operations::get_metadata_children::get_metadata_children`].
    pub async fn get_metadata_children(&self,input:operations::get_metadata_children::GetMetadataChildren) -> std::result::Result<operations::get_metadata_children::GetMetadataChildrenSuccess,operations::get_metadata_children::GetMetadataChildrenError> { operations::get_metadata_children::get_metadata_children(self,input).await }
    /// GET /library/metadata/{id}/grandchildren. See [`operations::get_metadata_grandchildren::get_metadata_grandchildren`].
    pub async fn get_metadata_grandchildren(&self,input:operations::get_metadata_grandchildren::GetMetadataGrandchildren) -> std::result::Result<operations::get_metadata_grandchildren::GetMetadataGrandchildrenSuccess,operations::get_metadata_grandchildren::GetMetadataGrandchildrenError> { operations::get_metadata_grandchildren::get_metadata_grandchildren(self,input).await }
    /// GET /library/metadata/{id}/nearest. See [`operations::get_nearest_metadata::get_nearest_metadata`].
    pub async fn get_nearest_metadata(&self,input:operations::get_nearest_metadata::GetNearestMetadata) -> std::result::Result<operations::get_nearest_metadata::GetNearestMetadataSuccess,operations::get_nearest_metadata::GetNearestMetadataError> { operations::get_nearest_metadata::get_nearest_metadata(self,input).await }
    /// POST /library/metadata/{id}/posters. See [`operations::upload_poster::upload_poster`].
    pub async fn upload_poster(&self,input:operations::upload_poster::UploadPoster) -> std::result::Result<operations::upload_poster::UploadPosterSuccess,operations::upload_poster::UploadPosterError> { operations::upload_poster::upload_poster(self,input).await }
    /// PUT /library/optimize. See [`operations::optimize_database::optimize_database`].
    pub async fn optimize_database(&self,input:operations::optimize_database::OptimizeDatabase) -> std::result::Result<operations::optimize_database::OptimizeDatabaseSuccess,operations::optimize_database::OptimizeDatabaseError> { operations::optimize_database::optimize_database(self,input).await }
    /// Call with every optional input absent.
    pub async fn optimize_database_default(&self) -> std::result::Result<operations::optimize_database::OptimizeDatabaseSuccess,operations::optimize_database::OptimizeDatabaseError> { self.optimize_database(operations::optimize_database::OptimizeDatabase::new()).await }
    /// PUT /library/parts/{partId}. See [`operations::set_stream_selection::set_stream_selection`].
    pub async fn set_stream_selection(&self,input:operations::set_stream_selection::SetStreamSelection) -> std::result::Result<operations::set_stream_selection::SetStreamSelectionSuccess,operations::set_stream_selection::SetStreamSelectionError> { operations::set_stream_selection::set_stream_selection(self,input).await }
    /// GET /library/parts/{partId}/indexes/{index}. See [`operations::get_part_index::get_part_index`].
    pub async fn get_part_index(&self,input:operations::get_part_index::GetPartIndex) -> std::result::Result<operations::get_part_index::GetPartIndexSuccess,operations::get_part_index::GetPartIndexError> { operations::get_part_index::get_part_index(self,input).await }
    /// GET /library/parts/{partId}/indexes/{index}/{offset}. See [`operations::get_image_from_bif::get_image_from_bif`].
    pub async fn get_image_from_bif(&self,input:operations::get_image_from_bif::GetImageFromBif) -> std::result::Result<operations::get_image_from_bif::GetImageFromBifSuccess,operations::get_image_from_bif::GetImageFromBifError> { operations::get_image_from_bif::get_image_from_bif(self,input).await }
    /// GET /library/parts/{partId}/{changestamp}/{filename}. See [`operations::get_media_part::get_media_part`].
    pub async fn get_media_part(&self,input:operations::get_media_part::GetMediaPart) -> std::result::Result<operations::get_media_part::GetMediaPartSuccess,operations::get_media_part::GetMediaPartError> { operations::get_media_part::get_media_part(self,input).await }
    /// GET /library/people/{personId}. See [`operations::get_person::get_person`].
    pub async fn get_person(&self,input:operations::get_person::GetPerson) -> std::result::Result<operations::get_person::GetPersonSuccess,operations::get_person::GetPersonError> { operations::get_person::get_person(self,input).await }
    /// GET /library/people/{personId}/media. See [`operations::list_person_media::list_person_media`].
    pub async fn list_person_media(&self,input:operations::list_person_media::ListPersonMedia) -> std::result::Result<operations::list_person_media::ListPersonMediaSuccess,operations::list_person_media::ListPersonMediaError> { operations::list_person_media::list_person_media(self,input).await }
    /// GET /library/randomArtwork. See [`operations::get_random_artwork::get_random_artwork`].
    pub async fn get_random_artwork(&self,input:operations::get_random_artwork::GetRandomArtwork) -> std::result::Result<operations::get_random_artwork::GetRandomArtworkSuccess,operations::get_random_artwork::GetRandomArtworkError> { operations::get_random_artwork::get_random_artwork(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_random_artwork_default(&self) -> std::result::Result<operations::get_random_artwork::GetRandomArtworkSuccess,operations::get_random_artwork::GetRandomArtworkError> { self.get_random_artwork(operations::get_random_artwork::GetRandomArtwork::new()).await }
    /// GET /library/recentlyAdded. See [`operations::get_recently_added_global::get_recently_added_global`].
    pub async fn get_recently_added_global(&self,input:operations::get_recently_added_global::GetRecentlyAddedGlobal) -> std::result::Result<operations::get_recently_added_global::GetRecentlyAddedGlobalSuccess,operations::get_recently_added_global::GetRecentlyAddedGlobalError> { operations::get_recently_added_global::get_recently_added_global(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_recently_added_global_default(&self) -> std::result::Result<operations::get_recently_added_global::GetRecentlyAddedGlobalSuccess,operations::get_recently_added_global::GetRecentlyAddedGlobalError> { self.get_recently_added_global(operations::get_recently_added_global::GetRecentlyAddedGlobal::new()).await }
    /// GET /library/search. See [`operations::search_discover::search_discover`].
    pub async fn search_discover(&self,input:operations::search_discover::SearchDiscover) -> std::result::Result<operations::search_discover::SearchDiscoverSuccess,operations::search_discover::SearchDiscoverError> { operations::search_discover::search_discover(self,input).await }
    /// Call with every optional input absent.
    pub async fn search_discover_default(&self) -> std::result::Result<operations::search_discover::SearchDiscoverSuccess,operations::search_discover::SearchDiscoverError> { self.search_discover(operations::search_discover::SearchDiscover::new()).await }
    /// GET /library/sections. See [`operations::get_library_sections_fallback::get_library_sections_fallback`].
    pub async fn get_library_sections_fallback(&self,input:operations::get_library_sections_fallback::GetLibrarySectionsFallback) -> std::result::Result<operations::get_library_sections_fallback::GetLibrarySectionsFallbackSuccess,operations::get_library_sections_fallback::GetLibrarySectionsFallbackError> { operations::get_library_sections_fallback::get_library_sections_fallback(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_library_sections_fallback_default(&self) -> std::result::Result<operations::get_library_sections_fallback::GetLibrarySectionsFallbackSuccess,operations::get_library_sections_fallback::GetLibrarySectionsFallbackError> { self.get_library_sections_fallback(operations::get_library_sections_fallback::GetLibrarySectionsFallback::new()).await }
    /// POST /library/sections. See [`operations::add_section::add_section`].
    pub async fn add_section(&self,input:operations::add_section::AddSection) -> std::result::Result<operations::add_section::AddSectionSuccess,operations::add_section::AddSectionError> { operations::add_section::add_section(self,input).await }
    /// GET /library/sections/all. See [`operations::get_sections::get_sections`].
    pub async fn get_sections(&self,input:operations::get_sections::GetSections) -> std::result::Result<operations::get_sections::GetSectionsSuccess,operations::get_sections::GetSectionsError> { operations::get_sections::get_sections(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_sections_default(&self) -> std::result::Result<operations::get_sections::GetSectionsSuccess,operations::get_sections::GetSectionsError> { self.get_sections(operations::get_sections::GetSections::new()).await }
    /// DELETE /library/sections/all/refresh. See [`operations::stop_all_refreshes::stop_all_refreshes`].
    pub async fn stop_all_refreshes(&self,input:operations::stop_all_refreshes::StopAllRefreshes) -> std::result::Result<operations::stop_all_refreshes::StopAllRefreshesSuccess,operations::stop_all_refreshes::StopAllRefreshesError> { operations::stop_all_refreshes::stop_all_refreshes(self,input).await }
    /// Call with every optional input absent.
    pub async fn stop_all_refreshes_default(&self) -> std::result::Result<operations::stop_all_refreshes::StopAllRefreshesSuccess,operations::stop_all_refreshes::StopAllRefreshesError> { self.stop_all_refreshes(operations::stop_all_refreshes::StopAllRefreshes::new()).await }
    /// GET /library/sections/prefs. See [`operations::get_sections_prefs::get_sections_prefs`].
    pub async fn get_sections_prefs(&self,input:operations::get_sections_prefs::GetSectionsPrefs) -> std::result::Result<operations::get_sections_prefs::GetSectionsPrefsSuccess,operations::get_sections_prefs::GetSectionsPrefsError> { operations::get_sections_prefs::get_sections_prefs(self,input).await }
    /// POST /library/sections/refresh. See [`operations::refresh_sections_metadata::refresh_sections_metadata`].
    pub async fn refresh_sections_metadata(&self,input:operations::refresh_sections_metadata::RefreshSectionsMetadata) -> std::result::Result<operations::refresh_sections_metadata::RefreshSectionsMetadataSuccess,operations::refresh_sections_metadata::RefreshSectionsMetadataError> { operations::refresh_sections_metadata::refresh_sections_metadata(self,input).await }
    /// Call with every optional input absent.
    pub async fn refresh_sections_metadata_default(&self) -> std::result::Result<operations::refresh_sections_metadata::RefreshSectionsMetadataSuccess,operations::refresh_sections_metadata::RefreshSectionsMetadataError> { self.refresh_sections_metadata(operations::refresh_sections_metadata::RefreshSectionsMetadata::new()).await }
    /// GET /library/sections/watchlist/all. See [`operations::get_watchlist::get_watchlist`].
    pub async fn get_watchlist(&self,input:operations::get_watchlist::GetWatchlist) -> std::result::Result<operations::get_watchlist::GetWatchlistSuccess,operations::get_watchlist::GetWatchlistError> { operations::get_watchlist::get_watchlist(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_watchlist_default(&self) -> std::result::Result<operations::get_watchlist::GetWatchlistSuccess,operations::get_watchlist::GetWatchlistError> { self.get_watchlist(operations::get_watchlist::GetWatchlist::new()).await }
    /// DELETE /library/sections/{sectionId}. See [`operations::delete_library_section::delete_library_section`].
    pub async fn delete_library_section(&self,input:operations::delete_library_section::DeleteLibrarySection) -> std::result::Result<operations::delete_library_section::DeleteLibrarySectionSuccess,operations::delete_library_section::DeleteLibrarySectionError> { operations::delete_library_section::delete_library_section(self,input).await }
    /// GET /library/sections/{sectionId}. See [`operations::get_library_details::get_library_details`].
    pub async fn get_library_details(&self,input:operations::get_library_details::GetLibraryDetails) -> std::result::Result<operations::get_library_details::GetLibraryDetailsSuccess,operations::get_library_details::GetLibraryDetailsError> { operations::get_library_details::get_library_details(self,input).await }
    /// PUT /library/sections/{sectionId}. See [`operations::edit_section::edit_section`].
    pub async fn edit_section(&self,input:operations::edit_section::EditSection) -> std::result::Result<operations::edit_section::EditSectionSuccess,operations::edit_section::EditSectionError> { operations::edit_section::edit_section(self,input).await }
    /// GET /library/sections/{sectionId}/albums. See [`operations::get_albums::get_albums`].
    pub async fn get_albums(&self,input:operations::get_albums::GetAlbums) -> std::result::Result<operations::get_albums::GetAlbumsSuccess,operations::get_albums::GetAlbumsError> { operations::get_albums::get_albums(self,input).await }
    /// GET /library/sections/{sectionId}/all. See [`operations::list_content::list_content`].
    pub async fn list_content(&self,input:operations::list_content::ListContent) -> std::result::Result<operations::list_content::ListContentSuccess,operations::list_content::ListContentError> { operations::list_content::list_content(self,input).await }
    /// PUT /library/sections/{sectionId}/all. See [`operations::update_items::update_items`].
    pub async fn update_items(&self,input:operations::update_items::UpdateItems) -> std::result::Result<operations::update_items::UpdateItemsSuccess,operations::update_items::UpdateItemsError> { operations::update_items::update_items(self,input).await }
    /// GET /library/sections/{sectionId}/allLeaves. See [`operations::get_all_leaves::get_all_leaves`].
    pub async fn get_all_leaves(&self,input:operations::get_all_leaves::GetAllLeaves) -> std::result::Result<operations::get_all_leaves::GetAllLeavesSuccess,operations::get_all_leaves::GetAllLeavesError> { operations::get_all_leaves::get_all_leaves(self,input).await }
    /// PUT /library/sections/{sectionId}/analyze. See [`operations::start_analysis::start_analysis`].
    pub async fn start_analysis(&self,input:operations::start_analysis::StartAnalysis) -> std::result::Result<operations::start_analysis::StartAnalysisSuccess,operations::start_analysis::StartAnalysisError> { operations::start_analysis::start_analysis(self,input).await }
    /// GET /library/sections/{sectionId}/arts. See [`operations::get_arts::get_arts`].
    pub async fn get_arts(&self,input:operations::get_arts::GetArts) -> std::result::Result<operations::get_arts::GetArtsSuccess,operations::get_arts::GetArtsError> { operations::get_arts::get_arts(self,input).await }
    /// GET /library/sections/{sectionId}/autocomplete. See [`operations::autocomplete::autocomplete`].
    pub async fn autocomplete(&self,input:operations::autocomplete::Autocomplete) -> std::result::Result<operations::autocomplete::AutocompleteSuccess,operations::autocomplete::AutocompleteError> { operations::autocomplete::autocomplete(self,input).await }
    /// GET /library/sections/{sectionId}/categories. See [`operations::get_categories::get_categories`].
    pub async fn get_categories(&self,input:operations::get_categories::GetCategories) -> std::result::Result<operations::get_categories::GetCategoriesSuccess,operations::get_categories::GetCategoriesError> { operations::get_categories::get_categories(self,input).await }
    /// GET /library/sections/{sectionId}/cluster. See [`operations::get_cluster::get_cluster`].
    pub async fn get_cluster(&self,input:operations::get_cluster::GetCluster) -> std::result::Result<operations::get_cluster::GetClusterSuccess,operations::get_cluster::GetClusterError> { operations::get_cluster::get_cluster(self,input).await }
    /// GET /library/sections/{sectionId}/collections. See [`operations::get_collections::get_collections`].
    pub async fn get_collections(&self,input:operations::get_collections::GetCollections) -> std::result::Result<operations::get_collections::GetCollectionsSuccess,operations::get_collections::GetCollectionsError> { operations::get_collections::get_collections(self,input).await }
    /// DELETE /library/sections/{sectionId}/collection/{collectionId}. See [`operations::delete_collection::delete_collection`].
    pub async fn delete_collection(&self,input:operations::delete_collection::DeleteCollection) -> std::result::Result<operations::delete_collection::DeleteCollectionSuccess,operations::delete_collection::DeleteCollectionError> { operations::delete_collection::delete_collection(self,input).await }
    /// GET /library/sections/{sectionId}/common. See [`operations::get_common::get_common`].
    pub async fn get_common(&self,input:operations::get_common::GetCommon) -> std::result::Result<operations::get_common::GetCommonSuccess,operations::get_common::GetCommonError> { operations::get_common::get_common(self,input).await }
    /// GET /library/sections/{sectionId}/composite/{updatedAt}. See [`operations::get_section_image::get_section_image`].
    pub async fn get_section_image(&self,input:operations::get_section_image::GetSectionImage) -> std::result::Result<operations::get_section_image::GetSectionImageSuccess,operations::get_section_image::GetSectionImageError> { operations::get_section_image::get_section_image(self,input).await }
    /// GET /library/sections/{sectionId}/computePath. See [`operations::get_sonic_path::get_sonic_path`].
    pub async fn get_sonic_path(&self,input:operations::get_sonic_path::GetSonicPath) -> std::result::Result<operations::get_sonic_path::GetSonicPathSuccess,operations::get_sonic_path::GetSonicPathError> { operations::get_sonic_path::get_sonic_path(self,input).await }
    /// GET /library/sections/{sectionId}/contentRating. See [`operations::get_by_content_rating::get_by_content_rating`].
    pub async fn get_by_content_rating(&self,input:operations::get_by_content_rating::GetByContentRating) -> std::result::Result<operations::get_by_content_rating::GetByContentRatingSuccess,operations::get_by_content_rating::GetByContentRatingError> { operations::get_by_content_rating::get_by_content_rating(self,input).await }
    /// GET /library/sections/{sectionId}/decade. See [`operations::get_by_decade::get_by_decade`].
    pub async fn get_by_decade(&self,input:operations::get_by_decade::GetByDecade) -> std::result::Result<operations::get_by_decade::GetByDecadeSuccess,operations::get_by_decade::GetByDecadeError> { operations::get_by_decade::get_by_decade(self,input).await }
    /// PUT /library/sections/{sectionId}/emptyTrash. See [`operations::empty_trash_put::empty_trash_put`].
    pub async fn empty_trash_put(&self,input:operations::empty_trash_put::EmptyTrashPut) -> std::result::Result<operations::empty_trash_put::EmptyTrashPutSuccess,operations::empty_trash_put::EmptyTrashPutError> { operations::empty_trash_put::empty_trash_put(self,input).await }
    /// GET /library/sections/{sectionId}/filters. See [`operations::get_section_filters::get_section_filters`].
    pub async fn get_section_filters(&self,input:operations::get_section_filters::GetSectionFilters) -> std::result::Result<operations::get_section_filters::GetSectionFiltersSuccess,operations::get_section_filters::GetSectionFiltersError> { operations::get_section_filters::get_section_filters(self,input).await }
    /// GET /library/sections/{sectionId}/firstCharacter. See [`operations::get_first_characters::get_first_characters`].
    pub async fn get_first_characters(&self,input:operations::get_first_characters::GetFirstCharacters) -> std::result::Result<operations::get_first_characters::GetFirstCharactersSuccess,operations::get_first_characters::GetFirstCharactersError> { operations::get_first_characters::get_first_characters(self,input).await }
    /// GET /library/sections/{sectionId}/folder. See [`operations::get_section_folder::get_section_folder`].
    pub async fn get_section_folder(&self,input:operations::get_section_folder::GetSectionFolder) -> std::result::Result<operations::get_section_folder::GetSectionFolderSuccess,operations::get_section_folder::GetSectionFolderError> { operations::get_section_folder::get_section_folder(self,input).await }
    /// DELETE /library/sections/{sectionId}/indexes. See [`operations::delete_indexes::delete_indexes`].
    pub async fn delete_indexes(&self,input:operations::delete_indexes::DeleteIndexes) -> std::result::Result<operations::delete_indexes::DeleteIndexesSuccess,operations::delete_indexes::DeleteIndexesError> { operations::delete_indexes::delete_indexes(self,input).await }
    /// DELETE /library/sections/{sectionId}/intros. See [`operations::delete_intros::delete_intros`].
    pub async fn delete_intros(&self,input:operations::delete_intros::DeleteIntros) -> std::result::Result<operations::delete_intros::DeleteIntrosSuccess,operations::delete_intros::DeleteIntrosError> { operations::delete_intros::delete_intros(self,input).await }
    /// GET /library/sections/{sectionId}/label. See [`operations::get_section_labels::get_section_labels`].
    pub async fn get_section_labels(&self,input:operations::get_section_labels::GetSectionLabels) -> std::result::Result<operations::get_section_labels::GetSectionLabelsSuccess,operations::get_section_labels::GetSectionLabelsError> { operations::get_section_labels::get_section_labels(self,input).await }
    /// GET /library/sections/{sectionId}/location. See [`operations::get_folders::get_folders`].
    pub async fn get_folders(&self,input:operations::get_folders::GetFolders) -> std::result::Result<operations::get_folders::GetFoldersSuccess,operations::get_folders::GetFoldersError> { operations::get_folders::get_folders(self,input).await }
    /// GET /library/sections/{sectionId}/moment. See [`operations::list_moments::list_moments`].
    pub async fn list_moments(&self,input:operations::list_moments::ListMoments) -> std::result::Result<operations::list_moments::ListMomentsSuccess,operations::list_moments::ListMomentsError> { operations::list_moments::list_moments(self,input).await }
    /// GET /library/sections/{sectionId}/nearest. See [`operations::get_sonically_similar::get_sonically_similar`].
    pub async fn get_sonically_similar(&self,input:operations::get_sonically_similar::GetSonicallySimilar) -> std::result::Result<operations::get_sonically_similar::GetSonicallySimilarSuccess,operations::get_sonically_similar::GetSonicallySimilarError> { operations::get_sonically_similar::get_sonically_similar(self,input).await }
    /// GET /library/sections/{sectionId}/newest. See [`operations::get_newest_for_section::get_newest_for_section`].
    pub async fn get_newest_for_section(&self,input:operations::get_newest_for_section::GetNewestForSection) -> std::result::Result<operations::get_newest_for_section::GetNewestForSectionSuccess,operations::get_newest_for_section::GetNewestForSectionError> { operations::get_newest_for_section::get_newest_for_section(self,input).await }
    /// GET /library/sections/{sectionId}/onDeck. See [`operations::get_on_deck_for_section::get_on_deck_for_section`].
    pub async fn get_on_deck_for_section(&self,input:operations::get_on_deck_for_section::GetOnDeckForSection) -> std::result::Result<operations::get_on_deck_for_section::GetOnDeckForSectionSuccess,operations::get_on_deck_for_section::GetOnDeckForSectionError> { operations::get_on_deck_for_section::get_on_deck_for_section(self,input).await }
    /// GET /library/sections/{sectionId}/prefs. See [`operations::get_section_preferences::get_section_preferences`].
    pub async fn get_section_preferences(&self,input:operations::get_section_preferences::GetSectionPreferences) -> std::result::Result<operations::get_section_preferences::GetSectionPreferencesSuccess,operations::get_section_preferences::GetSectionPreferencesError> { operations::get_section_preferences::get_section_preferences(self,input).await }
    /// PUT /library/sections/{sectionId}/prefs. See [`operations::set_section_preferences::set_section_preferences`].
    pub async fn set_section_preferences(&self,input:operations::set_section_preferences::SetSectionPreferences) -> std::result::Result<operations::set_section_preferences::SetSectionPreferencesSuccess,operations::set_section_preferences::SetSectionPreferencesError> { operations::set_section_preferences::set_section_preferences(self,input).await }
    /// GET /library/sections/{sectionId}/recentlyAdded. See [`operations::get_recently_added_for_section::get_recently_added_for_section`].
    pub async fn get_recently_added_for_section(&self,input:operations::get_recently_added_for_section::GetRecentlyAddedForSection) -> std::result::Result<operations::get_recently_added_for_section::GetRecentlyAddedForSectionSuccess,operations::get_recently_added_for_section::GetRecentlyAddedForSectionError> { operations::get_recently_added_for_section::get_recently_added_for_section(self,input).await }
    /// DELETE /library/sections/{sectionId}/refresh. See [`operations::cancel_refresh::cancel_refresh`].
    pub async fn cancel_refresh(&self,input:operations::cancel_refresh::CancelRefresh) -> std::result::Result<operations::cancel_refresh::CancelRefreshSuccess,operations::cancel_refresh::CancelRefreshError> { operations::cancel_refresh::cancel_refresh(self,input).await }
    /// GET /library/sections/{sectionId}/refresh. See [`operations::refresh_section::refresh_section`].
    pub async fn refresh_section(&self,input:operations::refresh_section::RefreshSection) -> std::result::Result<operations::refresh_section::RefreshSectionSuccess,operations::refresh_section::RefreshSectionError> { operations::refresh_section::refresh_section(self,input).await }
    /// POST /library/sections/{sectionId}/refresh. See [`operations::refresh_section_post::refresh_section_post`].
    pub async fn refresh_section_post(&self,input:operations::refresh_section_post::RefreshSectionPost) -> std::result::Result<operations::refresh_section_post::RefreshSectionPostSuccess,operations::refresh_section_post::RefreshSectionPostError> { operations::refresh_section_post::refresh_section_post(self,input).await }
    /// GET /library/sections/{sectionId}/resolution. See [`operations::get_by_resolution::get_by_resolution`].
    pub async fn get_by_resolution(&self,input:operations::get_by_resolution::GetByResolution) -> std::result::Result<operations::get_by_resolution::GetByResolutionSuccess,operations::get_by_resolution::GetByResolutionError> { operations::get_by_resolution::get_by_resolution(self,input).await }
    /// GET /library/sections/{sectionId}/search. See [`operations::search_section::search_section`].
    pub async fn search_section(&self,input:operations::search_section::SearchSection) -> std::result::Result<operations::search_section::SearchSectionSuccess,operations::search_section::SearchSectionError> { operations::search_section::search_section(self,input).await }
    /// GET /library/sections/{sectionId}/sorts. See [`operations::get_available_sorts::get_available_sorts`].
    pub async fn get_available_sorts(&self,input:operations::get_available_sorts::GetAvailableSorts) -> std::result::Result<operations::get_available_sorts::GetAvailableSortsSuccess,operations::get_available_sorts::GetAvailableSortsError> { operations::get_available_sorts::get_available_sorts(self,input).await }
    /// GET /library/sections/{sectionId}/timeline. See [`operations::get_section_timeline::get_section_timeline`].
    pub async fn get_section_timeline(&self,input:operations::get_section_timeline::GetSectionTimeline) -> std::result::Result<operations::get_section_timeline::GetSectionTimelineSuccess,operations::get_section_timeline::GetSectionTimelineError> { operations::get_section_timeline::get_section_timeline(self,input).await }
    /// GET /library/sections/{sectionId}/unwatched. See [`operations::get_unwatched_for_section::get_unwatched_for_section`].
    pub async fn get_unwatched_for_section(&self,input:operations::get_unwatched_for_section::GetUnwatchedForSection) -> std::result::Result<operations::get_unwatched_for_section::GetUnwatchedForSectionSuccess,operations::get_unwatched_for_section::GetUnwatchedForSectionError> { operations::get_unwatched_for_section::get_unwatched_for_section(self,input).await }
    /// GET /library/sections/{sectionId}/year. See [`operations::get_by_year::get_by_year`].
    pub async fn get_by_year(&self,input:operations::get_by_year::GetByYear) -> std::result::Result<operations::get_by_year::GetByYearSuccess,operations::get_by_year::GetByYearError> { operations::get_by_year::get_by_year(self,input).await }
    /// DELETE /library/streams/{streamId}.{ext}. See [`operations::delete_stream::delete_stream`].
    pub async fn delete_stream(&self,input:operations::delete_stream::DeleteStream) -> std::result::Result<operations::delete_stream::DeleteStreamSuccess,operations::delete_stream::DeleteStreamError> { operations::delete_stream::delete_stream(self,input).await }
    /// GET /library/streams/{streamId}.{ext}. See [`operations::get_stream::get_stream`].
    pub async fn get_stream(&self,input:operations::get_stream::GetStream) -> std::result::Result<operations::get_stream::GetStreamSuccess,operations::get_stream::GetStreamError> { operations::get_stream::get_stream(self,input).await }
    /// PUT /library/streams/{streamId}.{ext}. See [`operations::set_stream_offset::set_stream_offset`].
    pub async fn set_stream_offset(&self,input:operations::set_stream_offset::SetStreamOffset) -> std::result::Result<operations::set_stream_offset::SetStreamOffsetSuccess,operations::set_stream_offset::SetStreamOffsetError> { operations::set_stream_offset::set_stream_offset(self,input).await }
    /// GET /library/streams/{streamId}/levels. See [`operations::get_stream_levels::get_stream_levels`].
    pub async fn get_stream_levels(&self,input:operations::get_stream_levels::GetStreamLevels) -> std::result::Result<operations::get_stream_levels::GetStreamLevelsSuccess,operations::get_stream_levels::GetStreamLevelsError> { operations::get_stream_levels::get_stream_levels(self,input).await }
    /// GET /library/streams/{streamId}/loudness. See [`operations::get_stream_loudness::get_stream_loudness`].
    pub async fn get_stream_loudness(&self,input:operations::get_stream_loudness::GetStreamLoudness) -> std::result::Result<operations::get_stream_loudness::GetStreamLoudnessSuccess,operations::get_stream_loudness::GetStreamLoudnessError> { operations::get_stream_loudness::get_stream_loudness(self,input).await }
    /// GET /library/tags. See [`operations::get_tags::get_tags`].
    pub async fn get_tags(&self,input:operations::get_tags::GetTags) -> std::result::Result<operations::get_tags::GetTagsSuccess,operations::get_tags::GetTagsError> { operations::get_tags::get_tags(self,input).await }
    /// GET /livetv/dvrs. See [`operations::list_dv_rs::list_dv_rs`].
    pub async fn list_dv_rs(&self,input:operations::list_dv_rs::ListDvRs) -> std::result::Result<operations::list_dv_rs::ListDvRsSuccess,operations::list_dv_rs::ListDvRsError> { operations::list_dv_rs::list_dv_rs(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_dv_rs_default(&self) -> std::result::Result<operations::list_dv_rs::ListDvRsSuccess,operations::list_dv_rs::ListDvRsError> { self.list_dv_rs(operations::list_dv_rs::ListDvRs::new()).await }
    /// POST /livetv/dvrs. See [`operations::create_dvr::create_dvr`].
    pub async fn create_dvr(&self,input:operations::create_dvr::CreateDvr) -> std::result::Result<operations::create_dvr::CreateDvrSuccess,operations::create_dvr::CreateDvrError> { operations::create_dvr::create_dvr(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_dvr_default(&self) -> std::result::Result<operations::create_dvr::CreateDvrSuccess,operations::create_dvr::CreateDvrError> { self.create_dvr(operations::create_dvr::CreateDvr::new()).await }
    /// DELETE /livetv/dvrs/{dvrId}. See [`operations::delete_dvr::delete_dvr`].
    pub async fn delete_dvr(&self,input:operations::delete_dvr::DeleteDvr) -> std::result::Result<operations::delete_dvr::DeleteDvrSuccess,operations::delete_dvr::DeleteDvrError> { operations::delete_dvr::delete_dvr(self,input).await }
    /// GET /livetv/dvrs/{dvrId}. See [`operations::get_dvr::get_dvr`].
    pub async fn get_dvr(&self,input:operations::get_dvr::GetDvr) -> std::result::Result<operations::get_dvr::GetDvrSuccess,operations::get_dvr::GetDvrError> { operations::get_dvr::get_dvr(self,input).await }
    /// PATCH /livetv/dvrs/{dvrId}. See [`operations::patch_dvr_settings::patch_dvr_settings`].
    pub async fn patch_dvr_settings(&self,input:operations::patch_dvr_settings::PatchDvrSettings) -> std::result::Result<operations::patch_dvr_settings::PatchDvrSettingsSuccess,operations::patch_dvr_settings::PatchDvrSettingsError> { operations::patch_dvr_settings::patch_dvr_settings(self,input).await }
    /// PUT /livetv/dvrs/{dvrId}. See [`operations::update_dvr_settings::update_dvr_settings`].
    pub async fn update_dvr_settings(&self,input:operations::update_dvr_settings::UpdateDvrSettings) -> std::result::Result<operations::update_dvr_settings::UpdateDvrSettingsSuccess,operations::update_dvr_settings::UpdateDvrSettingsError> { operations::update_dvr_settings::update_dvr_settings(self,input).await }
    /// GET /livetv/dvrs/{dvrId}/channels. See [`operations::get_dvr_channels::get_dvr_channels`].
    pub async fn get_dvr_channels(&self,input:operations::get_dvr_channels::GetDvrChannels) -> std::result::Result<operations::get_dvr_channels::GetDvrChannelsSuccess,operations::get_dvr_channels::GetDvrChannelsError> { operations::get_dvr_channels::get_dvr_channels(self,input).await }
    /// POST /livetv/dvrs/{dvrId}/channels/{channel}/tune. See [`operations::tune_channel::tune_channel`].
    pub async fn tune_channel(&self,input:operations::tune_channel::TuneChannel) -> std::result::Result<operations::tune_channel::TuneChannelSuccess,operations::tune_channel::TuneChannelError> { operations::tune_channel::tune_channel(self,input).await }
    /// DELETE /livetv/dvrs/{dvrId}/devices/{deviceId}. See [`operations::remove_device_from_dvr::remove_device_from_dvr`].
    pub async fn remove_device_from_dvr(&self,input:operations::remove_device_from_dvr::RemoveDeviceFromDvr) -> std::result::Result<operations::remove_device_from_dvr::RemoveDeviceFromDvrSuccess,operations::remove_device_from_dvr::RemoveDeviceFromDvrError> { operations::remove_device_from_dvr::remove_device_from_dvr(self,input).await }
    /// PUT /livetv/dvrs/{dvrId}/devices/{deviceId}. See [`operations::add_device_to_dvr::add_device_to_dvr`].
    pub async fn add_device_to_dvr(&self,input:operations::add_device_to_dvr::AddDeviceToDvr) -> std::result::Result<operations::add_device_to_dvr::AddDeviceToDvrSuccess,operations::add_device_to_dvr::AddDeviceToDvrError> { operations::add_device_to_dvr::add_device_to_dvr(self,input).await }
    /// GET /livetv/dvrs/{dvrId}/guide. See [`operations::get_dvr_guide::get_dvr_guide`].
    pub async fn get_dvr_guide(&self,input:operations::get_dvr_guide::GetDvrGuide) -> std::result::Result<operations::get_dvr_guide::GetDvrGuideSuccess,operations::get_dvr_guide::GetDvrGuideError> { operations::get_dvr_guide::get_dvr_guide(self,input).await }
    /// DELETE /livetv/dvrs/{dvrId}/lineups. See [`operations::delete_lineup::delete_lineup`].
    pub async fn delete_lineup(&self,input:operations::delete_lineup::DeleteLineup) -> std::result::Result<operations::delete_lineup::DeleteLineupSuccess,operations::delete_lineup::DeleteLineupError> { operations::delete_lineup::delete_lineup(self,input).await }
    /// PUT /livetv/dvrs/{dvrId}/lineups. See [`operations::add_lineup::add_lineup`].
    pub async fn add_lineup(&self,input:operations::add_lineup::AddLineup) -> std::result::Result<operations::add_lineup::AddLineupSuccess,operations::add_lineup::AddLineupError> { operations::add_lineup::add_lineup(self,input).await }
    /// PUT /livetv/dvrs/{dvrId}/prefs. See [`operations::set_dvr_preferences::set_dvr_preferences`].
    pub async fn set_dvr_preferences(&self,input:operations::set_dvr_preferences::SetDvrPreferences) -> std::result::Result<operations::set_dvr_preferences::SetDvrPreferencesSuccess,operations::set_dvr_preferences::SetDvrPreferencesError> { operations::set_dvr_preferences::set_dvr_preferences(self,input).await }
    /// GET /livetv/dvrs/{dvrId}/recordings. See [`operations::get_dvr_recordings_by_dvr::get_dvr_recordings_by_dvr`].
    pub async fn get_dvr_recordings_by_dvr(&self,input:operations::get_dvr_recordings_by_dvr::GetDvrRecordingsByDvr) -> std::result::Result<operations::get_dvr_recordings_by_dvr::GetDvrRecordingsByDvrSuccess,operations::get_dvr_recordings_by_dvr::GetDvrRecordingsByDvrError> { operations::get_dvr_recordings_by_dvr::get_dvr_recordings_by_dvr(self,input).await }
    /// DELETE /livetv/dvrs/{dvrId}/reloadGuide. See [`operations::stop_dvr_reload::stop_dvr_reload`].
    pub async fn stop_dvr_reload(&self,input:operations::stop_dvr_reload::StopDvrReload) -> std::result::Result<operations::stop_dvr_reload::StopDvrReloadSuccess,operations::stop_dvr_reload::StopDvrReloadError> { operations::stop_dvr_reload::stop_dvr_reload(self,input).await }
    /// POST /livetv/dvrs/{dvrId}/reloadGuide. See [`operations::reload_guide::reload_guide`].
    pub async fn reload_guide(&self,input:operations::reload_guide::ReloadGuide) -> std::result::Result<operations::reload_guide::ReloadGuideSuccess,operations::reload_guide::ReloadGuideError> { operations::reload_guide::reload_guide(self,input).await }
    /// GET /livetv/epg/channelmap. See [`operations::compute_channel_map::compute_channel_map`].
    pub async fn compute_channel_map(&self,input:operations::compute_channel_map::ComputeChannelMap) -> std::result::Result<operations::compute_channel_map::ComputeChannelMapSuccess,operations::compute_channel_map::ComputeChannelMapError> { operations::compute_channel_map::compute_channel_map(self,input).await }
    /// GET /livetv/epg/channels. See [`operations::get_channels::get_channels`].
    pub async fn get_channels(&self,input:operations::get_channels::GetChannels) -> std::result::Result<operations::get_channels::GetChannelsSuccess,operations::get_channels::GetChannelsError> { operations::get_channels::get_channels(self,input).await }
    /// GET /livetv/epg/countries. See [`operations::get_countries::get_countries`].
    pub async fn get_countries(&self,input:operations::get_countries::GetCountries) -> std::result::Result<operations::get_countries::GetCountriesSuccess,operations::get_countries::GetCountriesError> { operations::get_countries::get_countries(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_countries_default(&self) -> std::result::Result<operations::get_countries::GetCountriesSuccess,operations::get_countries::GetCountriesError> { self.get_countries(operations::get_countries::GetCountries::new()).await }
    /// GET /livetv/epg/countries/{country}/{epgId}/lineups. See [`operations::get_countries_lineups::get_countries_lineups`].
    pub async fn get_countries_lineups(&self,input:operations::get_countries_lineups::GetCountriesLineups) -> std::result::Result<operations::get_countries_lineups::GetCountriesLineupsSuccess,operations::get_countries_lineups::GetCountriesLineupsError> { operations::get_countries_lineups::get_countries_lineups(self,input).await }
    /// GET /livetv/epg/countries/{country}/{epgId}/regions. See [`operations::get_country_regions::get_country_regions`].
    pub async fn get_country_regions(&self,input:operations::get_country_regions::GetCountryRegions) -> std::result::Result<operations::get_country_regions::GetCountryRegionsSuccess,operations::get_country_regions::GetCountryRegionsError> { operations::get_country_regions::get_country_regions(self,input).await }
    /// GET /livetv/epg/countries/{country}/{epgId}/regions/{region}/lineups. See [`operations::list_lineups::list_lineups`].
    pub async fn list_lineups(&self,input:operations::list_lineups::ListLineups) -> std::result::Result<operations::list_lineups::ListLineupsSuccess,operations::list_lineups::ListLineupsError> { operations::list_lineups::list_lineups(self,input).await }
    /// GET /livetv/epg/languages. See [`operations::get_all_languages::get_all_languages`].
    pub async fn get_all_languages(&self,input:operations::get_all_languages::GetAllLanguages) -> std::result::Result<operations::get_all_languages::GetAllLanguagesSuccess,operations::get_all_languages::GetAllLanguagesError> { operations::get_all_languages::get_all_languages(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_all_languages_default(&self) -> std::result::Result<operations::get_all_languages::GetAllLanguagesSuccess,operations::get_all_languages::GetAllLanguagesError> { self.get_all_languages(operations::get_all_languages::GetAllLanguages::new()).await }
    /// GET /livetv/epg/lineup. See [`operations::get_lineup::get_lineup`].
    pub async fn get_lineup(&self,input:operations::get_lineup::GetLineup) -> std::result::Result<operations::get_lineup::GetLineupSuccess,operations::get_lineup::GetLineupError> { operations::get_lineup::get_lineup(self,input).await }
    /// GET /livetv/epg/lineupchannels. See [`operations::get_lineup_channels::get_lineup_channels`].
    pub async fn get_lineup_channels(&self,input:operations::get_lineup_channels::GetLineupChannels) -> std::result::Result<operations::get_lineup_channels::GetLineupChannelsSuccess,operations::get_lineup_channels::GetLineupChannelsError> { operations::get_lineup_channels::get_lineup_channels(self,input).await }
    /// GET /livetv/sessions. See [`operations::get_sessions::get_sessions`].
    pub async fn get_sessions(&self,input:operations::get_sessions::GetSessions) -> std::result::Result<operations::get_sessions::GetSessionsSuccess,operations::get_sessions::GetSessionsError> { operations::get_sessions::get_sessions(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_sessions_default(&self) -> std::result::Result<operations::get_sessions::GetSessionsSuccess,operations::get_sessions::GetSessionsError> { self.get_sessions(operations::get_sessions::GetSessions::new()).await }
    /// DELETE /livetv/sessions/{sessionId}. See [`operations::delete_live_tv_session::delete_live_tv_session`].
    pub async fn delete_live_tv_session(&self,input:operations::delete_live_tv_session::DeleteLiveTvSession) -> std::result::Result<operations::delete_live_tv_session::DeleteLiveTvSessionSuccess,operations::delete_live_tv_session::DeleteLiveTvSessionError> { operations::delete_live_tv_session::delete_live_tv_session(self,input).await }
    /// GET /livetv/sessions/{sessionId}. See [`operations::get_live_tv_session::get_live_tv_session`].
    pub async fn get_live_tv_session(&self,input:operations::get_live_tv_session::GetLiveTvSession) -> std::result::Result<operations::get_live_tv_session::GetLiveTvSessionSuccess,operations::get_live_tv_session::GetLiveTvSessionError> { operations::get_live_tv_session::get_live_tv_session(self,input).await }
    /// GET /livetv/sessions/{sessionId}/{consumerId}/index.m3u8. See [`operations::get_session_playlist_index::get_session_playlist_index`].
    pub async fn get_session_playlist_index(&self,input:operations::get_session_playlist_index::GetSessionPlaylistIndex) -> std::result::Result<operations::get_session_playlist_index::GetSessionPlaylistIndexSuccess,operations::get_session_playlist_index::GetSessionPlaylistIndexError> { operations::get_session_playlist_index::get_session_playlist_index(self,input).await }
    /// GET /livetv/sessions/{sessionId}/{consumerId}/{segmentId}. See [`operations::get_session_segment::get_session_segment`].
    pub async fn get_session_segment(&self,input:operations::get_session_segment::GetSessionSegment) -> std::result::Result<operations::get_session_segment::GetSessionSegmentSuccess,operations::get_session_segment::GetSessionSegmentError> { operations::get_session_segment::get_session_segment(self,input).await }
    /// POST /log. See [`operations::write_log::write_log`].
    pub async fn write_log(&self,input:operations::write_log::WriteLog) -> std::result::Result<operations::write_log::WriteLogSuccess,operations::write_log::WriteLogError> { operations::write_log::write_log(self,input).await }
    /// PUT /log. See [`operations::write_message::write_message`].
    pub async fn write_message(&self,input:operations::write_message::WriteMessage) -> std::result::Result<operations::write_message::WriteMessageSuccess,operations::write_message::WriteMessageError> { operations::write_message::write_message(self,input).await }
    /// Call with every optional input absent.
    pub async fn write_message_default(&self) -> std::result::Result<operations::write_message::WriteMessageSuccess,operations::write_message::WriteMessageError> { self.write_message(operations::write_message::WriteMessage::new()).await }
    /// POST /log/networked. See [`operations::enable_papertrail::enable_papertrail`].
    pub async fn enable_papertrail(&self,input:operations::enable_papertrail::EnablePapertrail) -> std::result::Result<operations::enable_papertrail::EnablePapertrailSuccess,operations::enable_papertrail::EnablePapertrailError> { operations::enable_papertrail::enable_papertrail(self,input).await }
    /// Call with every optional input absent.
    pub async fn enable_papertrail_default(&self) -> std::result::Result<operations::enable_papertrail::EnablePapertrailSuccess,operations::enable_papertrail::EnablePapertrailError> { self.enable_papertrail(operations::enable_papertrail::EnablePapertrail::new()).await }
    /// GET /media/grabbers. See [`operations::get_available_grabbers::get_available_grabbers`].
    pub async fn get_available_grabbers(&self,input:operations::get_available_grabbers::GetAvailableGrabbers) -> std::result::Result<operations::get_available_grabbers::GetAvailableGrabbersSuccess,operations::get_available_grabbers::GetAvailableGrabbersError> { operations::get_available_grabbers::get_available_grabbers(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_available_grabbers_default(&self) -> std::result::Result<operations::get_available_grabbers::GetAvailableGrabbersSuccess,operations::get_available_grabbers::GetAvailableGrabbersError> { self.get_available_grabbers(operations::get_available_grabbers::GetAvailableGrabbers::new()).await }
    /// GET /media/grabbers/devices. See [`operations::list_devices::list_devices`].
    pub async fn list_devices(&self,input:operations::list_devices::ListDevices) -> std::result::Result<operations::list_devices::ListDevicesSuccess,operations::list_devices::ListDevicesError> { operations::list_devices::list_devices(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_devices_default(&self) -> std::result::Result<operations::list_devices::ListDevicesSuccess,operations::list_devices::ListDevicesError> { self.list_devices(operations::list_devices::ListDevices::new()).await }
    /// POST /media/grabbers/devices. See [`operations::add_device::add_device`].
    pub async fn add_device(&self,input:operations::add_device::AddDevice) -> std::result::Result<operations::add_device::AddDeviceSuccess,operations::add_device::AddDeviceError> { operations::add_device::add_device(self,input).await }
    /// Call with every optional input absent.
    pub async fn add_device_default(&self) -> std::result::Result<operations::add_device::AddDeviceSuccess,operations::add_device::AddDeviceError> { self.add_device(operations::add_device::AddDevice::new()).await }
    /// GET /media/grabbers/devices/discover. See [`operations::discover_devices::discover_devices`].
    pub async fn discover_devices(&self,input:operations::discover_devices::DiscoverDevices) -> std::result::Result<operations::discover_devices::DiscoverDevicesSuccess,operations::discover_devices::DiscoverDevicesError> { operations::discover_devices::discover_devices(self,input).await }
    /// Call with every optional input absent.
    pub async fn discover_devices_default(&self) -> std::result::Result<operations::discover_devices::DiscoverDevicesSuccess,operations::discover_devices::DiscoverDevicesError> { self.discover_devices(operations::discover_devices::DiscoverDevices::new()).await }
    /// DELETE /media/grabbers/devices/{deviceId}. See [`operations::remove_device::remove_device`].
    pub async fn remove_device(&self,input:operations::remove_device::RemoveDevice) -> std::result::Result<operations::remove_device::RemoveDeviceSuccess,operations::remove_device::RemoveDeviceError> { operations::remove_device::remove_device(self,input).await }
    /// GET /media/grabbers/devices/{deviceId}. See [`operations::get_device_details::get_device_details`].
    pub async fn get_device_details(&self,input:operations::get_device_details::GetDeviceDetails) -> std::result::Result<operations::get_device_details::GetDeviceDetailsSuccess,operations::get_device_details::GetDeviceDetailsError> { operations::get_device_details::get_device_details(self,input).await }
    /// PUT /media/grabbers/devices/{deviceId}. See [`operations::modify_device::modify_device`].
    pub async fn modify_device(&self,input:operations::modify_device::ModifyDevice) -> std::result::Result<operations::modify_device::ModifyDeviceSuccess,operations::modify_device::ModifyDeviceError> { operations::modify_device::modify_device(self,input).await }
    /// PUT /media/grabbers/devices/{deviceId}/channelmap. See [`operations::set_channelmap::set_channelmap`].
    pub async fn set_channelmap(&self,input:operations::set_channelmap::SetChannelmap) -> std::result::Result<operations::set_channelmap::SetChannelmapSuccess,operations::set_channelmap::SetChannelmapError> { operations::set_channelmap::set_channelmap(self,input).await }
    /// GET /media/grabbers/devices/{deviceId}/channels. See [`operations::get_devices_channels::get_devices_channels`].
    pub async fn get_devices_channels(&self,input:operations::get_devices_channels::GetDevicesChannels) -> std::result::Result<operations::get_devices_channels::GetDevicesChannelsSuccess,operations::get_devices_channels::GetDevicesChannelsError> { operations::get_devices_channels::get_devices_channels(self,input).await }
    /// PUT /media/grabbers/devices/{deviceId}/prefs. See [`operations::set_device_preferences::set_device_preferences`].
    pub async fn set_device_preferences(&self,input:operations::set_device_preferences::SetDevicePreferences) -> std::result::Result<operations::set_device_preferences::SetDevicePreferencesSuccess,operations::set_device_preferences::SetDevicePreferencesError> { operations::set_device_preferences::set_device_preferences(self,input).await }
    /// DELETE /media/grabbers/devices/{deviceId}/scan. See [`operations::stop_scan::stop_scan`].
    pub async fn stop_scan(&self,input:operations::stop_scan::StopScan) -> std::result::Result<operations::stop_scan::StopScanSuccess,operations::stop_scan::StopScanError> { operations::stop_scan::stop_scan(self,input).await }
    /// POST /media/grabbers/devices/{deviceId}/scan. See [`operations::scan::scan`].
    pub async fn scan(&self,input:operations::scan::Scan) -> std::result::Result<operations::scan::ScanSuccess,operations::scan::ScanError> { operations::scan::scan(self,input).await }
    /// GET /media/grabbers/devices/{deviceId}/thumb/{version}. See [`operations::get_thumb::get_thumb`].
    pub async fn get_thumb(&self,input:operations::get_thumb::GetThumb) -> std::result::Result<operations::get_thumb::GetThumbSuccess,operations::get_thumb::GetThumbError> { operations::get_thumb::get_thumb(self,input).await }
    /// DELETE /media/grabbers/operations/{operationId}. See [`operations::cancel_grab::cancel_grab`].
    pub async fn cancel_grab(&self,input:operations::cancel_grab::CancelGrab) -> std::result::Result<operations::cancel_grab::CancelGrabSuccess,operations::cancel_grab::CancelGrabError> { operations::cancel_grab::cancel_grab(self,input).await }
    /// GET /media/providers. See [`operations::list_providers::list_providers`].
    pub async fn list_providers(&self,input:operations::list_providers::ListProviders) -> std::result::Result<operations::list_providers::ListProvidersSuccess,operations::list_providers::ListProvidersError> { operations::list_providers::list_providers(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_providers_default(&self) -> std::result::Result<operations::list_providers::ListProvidersSuccess,operations::list_providers::ListProvidersError> { self.list_providers(operations::list_providers::ListProviders::new()).await }
    /// POST /media/providers. See [`operations::add_provider::add_provider`].
    pub async fn add_provider(&self,input:operations::add_provider::AddProvider) -> std::result::Result<operations::add_provider::AddProviderSuccess,operations::add_provider::AddProviderError> { operations::add_provider::add_provider(self,input).await }
    /// POST /media/providers/refresh. See [`operations::refresh_providers::refresh_providers`].
    pub async fn refresh_providers(&self,input:operations::refresh_providers::RefreshProviders) -> std::result::Result<operations::refresh_providers::RefreshProvidersSuccess,operations::refresh_providers::RefreshProvidersError> { operations::refresh_providers::refresh_providers(self,input).await }
    /// Call with every optional input absent.
    pub async fn refresh_providers_default(&self) -> std::result::Result<operations::refresh_providers::RefreshProvidersSuccess,operations::refresh_providers::RefreshProvidersError> { self.refresh_providers(operations::refresh_providers::RefreshProviders::new()).await }
    /// DELETE /media/providers/{provider}. See [`operations::delete_media_provider::delete_media_provider`].
    pub async fn delete_media_provider(&self,input:operations::delete_media_provider::DeleteMediaProvider) -> std::result::Result<operations::delete_media_provider::DeleteMediaProviderSuccess,operations::delete_media_provider::DeleteMediaProviderError> { operations::delete_media_provider::delete_media_provider(self,input).await }
    /// GET /media/subscriptions. See [`operations::get_all_subscriptions::get_all_subscriptions`].
    pub async fn get_all_subscriptions(&self,input:operations::get_all_subscriptions::GetAllSubscriptions) -> std::result::Result<operations::get_all_subscriptions::GetAllSubscriptionsSuccess,operations::get_all_subscriptions::GetAllSubscriptionsError> { operations::get_all_subscriptions::get_all_subscriptions(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_all_subscriptions_default(&self) -> std::result::Result<operations::get_all_subscriptions::GetAllSubscriptionsSuccess,operations::get_all_subscriptions::GetAllSubscriptionsError> { self.get_all_subscriptions(operations::get_all_subscriptions::GetAllSubscriptions::new()).await }
    /// POST /media/subscriptions. See [`operations::create_subscription::create_subscription`].
    pub async fn create_subscription(&self,input:operations::create_subscription::CreateSubscription) -> std::result::Result<operations::create_subscription::CreateSubscriptionSuccess,operations::create_subscription::CreateSubscriptionError> { operations::create_subscription::create_subscription(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_subscription_default(&self) -> std::result::Result<operations::create_subscription::CreateSubscriptionSuccess,operations::create_subscription::CreateSubscriptionError> { self.create_subscription(operations::create_subscription::CreateSubscription::new()).await }
    /// POST /media/subscriptions/process. See [`operations::process_subscriptions::process_subscriptions`].
    pub async fn process_subscriptions(&self,input:operations::process_subscriptions::ProcessSubscriptions) -> std::result::Result<operations::process_subscriptions::ProcessSubscriptionsSuccess,operations::process_subscriptions::ProcessSubscriptionsError> { operations::process_subscriptions::process_subscriptions(self,input).await }
    /// Call with every optional input absent.
    pub async fn process_subscriptions_default(&self) -> std::result::Result<operations::process_subscriptions::ProcessSubscriptionsSuccess,operations::process_subscriptions::ProcessSubscriptionsError> { self.process_subscriptions(operations::process_subscriptions::ProcessSubscriptions::new()).await }
    /// GET /media/subscriptions/scheduled. See [`operations::get_scheduled_recordings::get_scheduled_recordings`].
    pub async fn get_scheduled_recordings(&self,input:operations::get_scheduled_recordings::GetScheduledRecordings) -> std::result::Result<operations::get_scheduled_recordings::GetScheduledRecordingsSuccess,operations::get_scheduled_recordings::GetScheduledRecordingsError> { operations::get_scheduled_recordings::get_scheduled_recordings(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_scheduled_recordings_default(&self) -> std::result::Result<operations::get_scheduled_recordings::GetScheduledRecordingsSuccess,operations::get_scheduled_recordings::GetScheduledRecordingsError> { self.get_scheduled_recordings(operations::get_scheduled_recordings::GetScheduledRecordings::new()).await }
    /// GET /media/subscriptions/template. See [`operations::get_template::get_template`].
    pub async fn get_template(&self,input:operations::get_template::GetTemplate) -> std::result::Result<operations::get_template::GetTemplateSuccess,operations::get_template::GetTemplateError> { operations::get_template::get_template(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_template_default(&self) -> std::result::Result<operations::get_template::GetTemplateSuccess,operations::get_template::GetTemplateError> { self.get_template(operations::get_template::GetTemplate::new()).await }
    /// DELETE /media/subscriptions/{subscriptionId}. See [`operations::delete_subscription::delete_subscription`].
    pub async fn delete_subscription(&self,input:operations::delete_subscription::DeleteSubscription) -> std::result::Result<operations::delete_subscription::DeleteSubscriptionSuccess,operations::delete_subscription::DeleteSubscriptionError> { operations::delete_subscription::delete_subscription(self,input).await }
    /// GET /media/subscriptions/{subscriptionId}. See [`operations::get_subscription::get_subscription`].
    pub async fn get_subscription(&self,input:operations::get_subscription::GetSubscription) -> std::result::Result<operations::get_subscription::GetSubscriptionSuccess,operations::get_subscription::GetSubscriptionError> { operations::get_subscription::get_subscription(self,input).await }
    /// PUT /media/subscriptions/{subscriptionId}. See [`operations::edit_subscription_preferences::edit_subscription_preferences`].
    pub async fn edit_subscription_preferences(&self,input:operations::edit_subscription_preferences::EditSubscriptionPreferences) -> std::result::Result<operations::edit_subscription_preferences::EditSubscriptionPreferencesSuccess,operations::edit_subscription_preferences::EditSubscriptionPreferencesError> { operations::edit_subscription_preferences::edit_subscription_preferences(self,input).await }
    /// PUT /media/subscriptions/{subscriptionId}/move. See [`operations::reorder_subscription::reorder_subscription`].
    pub async fn reorder_subscription(&self,input:operations::reorder_subscription::ReorderSubscription) -> std::result::Result<operations::reorder_subscription::ReorderSubscriptionSuccess,operations::reorder_subscription::ReorderSubscriptionError> { operations::reorder_subscription::reorder_subscription(self,input).await }
    /// GET /myplex/account. See [`operations::get_my_plex_account::get_my_plex_account`].
    pub async fn get_my_plex_account(&self,input:operations::get_my_plex_account::GetMyPlexAccount) -> std::result::Result<operations::get_my_plex_account::GetMyPlexAccountSuccess,operations::get_my_plex_account::GetMyPlexAccountError> { operations::get_my_plex_account::get_my_plex_account(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_my_plex_account_default(&self) -> std::result::Result<operations::get_my_plex_account::GetMyPlexAccountSuccess,operations::get_my_plex_account::GetMyPlexAccountError> { self.get_my_plex_account(operations::get_my_plex_account::GetMyPlexAccount::new()).await }
    /// POST /myplex/claim. See [`operations::claim_server::claim_server`].
    pub async fn claim_server(&self,input:operations::claim_server::ClaimServer) -> std::result::Result<operations::claim_server::ClaimServerSuccess,operations::claim_server::ClaimServerError> { operations::claim_server::claim_server(self,input).await }
    /// Call with every optional input absent.
    pub async fn claim_server_default(&self) -> std::result::Result<operations::claim_server::ClaimServerSuccess,operations::claim_server::ClaimServerError> { self.claim_server(operations::claim_server::ClaimServer::new()).await }
    /// PUT /myplex/refreshReachability. See [`operations::refresh_reachability::refresh_reachability`].
    pub async fn refresh_reachability(&self,input:operations::refresh_reachability::RefreshReachability) -> std::result::Result<operations::refresh_reachability::RefreshReachabilitySuccess,operations::refresh_reachability::RefreshReachabilityError> { operations::refresh_reachability::refresh_reachability(self,input).await }
    /// Call with every optional input absent.
    pub async fn refresh_reachability_default(&self) -> std::result::Result<operations::refresh_reachability::RefreshReachabilitySuccess,operations::refresh_reachability::RefreshReachabilityError> { self.refresh_reachability(operations::refresh_reachability::RefreshReachability::new()).await }
    /// GET /photo/:/transcode. See [`operations::transcode_image::transcode_image`].
    pub async fn transcode_image(&self,input:operations::transcode_image::TranscodeImage) -> std::result::Result<operations::transcode_image::TranscodeImageSuccess,operations::transcode_image::TranscodeImageError> { operations::transcode_image::transcode_image(self,input).await }
    /// Call with every optional input absent.
    pub async fn transcode_image_default(&self) -> std::result::Result<operations::transcode_image::TranscodeImageSuccess,operations::transcode_image::TranscodeImageError> { self.transcode_image(operations::transcode_image::TranscodeImage::new()).await }
    /// GET /ping. See [`operations::ping::ping`].
    pub async fn ping(&self,input:operations::ping::Ping) -> std::result::Result<operations::ping::PingSuccess,operations::ping::PingError> { operations::ping::ping(self,input).await }
    /// Call with every optional input absent.
    pub async fn ping_default(&self) -> std::result::Result<operations::ping::PingSuccess,operations::ping::PingError> { self.ping(operations::ping::Ping::new()).await }
    /// POST /pins.xml. See [`operations::create_legacy_pin::create_legacy_pin`].
    pub async fn create_legacy_pin(&self,input:operations::create_legacy_pin::CreateLegacyPin) -> std::result::Result<operations::create_legacy_pin::CreateLegacyPinSuccess,operations::create_legacy_pin::CreateLegacyPinError> { operations::create_legacy_pin::create_legacy_pin(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_legacy_pin_default(&self) -> std::result::Result<operations::create_legacy_pin::CreateLegacyPinSuccess,operations::create_legacy_pin::CreateLegacyPinError> { self.create_legacy_pin(operations::create_legacy_pin::CreateLegacyPin::new()).await }
    /// POST /pins. See [`operations::create_o_auth_pin::create_o_auth_pin`].
    pub async fn create_o_auth_pin(&self,input:operations::create_o_auth_pin::CreateOAuthPin) -> std::result::Result<operations::create_o_auth_pin::CreateOAuthPinSuccess,operations::create_o_auth_pin::CreateOAuthPinError> { operations::create_o_auth_pin::create_o_auth_pin(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_o_auth_pin_default(&self) -> std::result::Result<operations::create_o_auth_pin::CreateOAuthPinSuccess,operations::create_o_auth_pin::CreateOAuthPinError> { self.create_o_auth_pin(operations::create_o_auth_pin::CreateOAuthPin::new()).await }
    /// PUT /pins/link. See [`operations::link_o_auth_pin::link_o_auth_pin`].
    pub async fn link_o_auth_pin(&self,input:operations::link_o_auth_pin::LinkOAuthPin) -> std::result::Result<operations::link_o_auth_pin::LinkOAuthPinSuccess,operations::link_o_auth_pin::LinkOAuthPinError> { operations::link_o_auth_pin::link_o_auth_pin(self,input).await }
    /// Call with every optional input absent.
    pub async fn link_o_auth_pin_default(&self) -> std::result::Result<operations::link_o_auth_pin::LinkOAuthPinSuccess,operations::link_o_auth_pin::LinkOAuthPinError> { self.link_o_auth_pin(operations::link_o_auth_pin::LinkOAuthPin::new()).await }
    /// GET /pins/{pinId}. See [`operations::get_o_auth_pin::get_o_auth_pin`].
    pub async fn get_o_auth_pin(&self,input:operations::get_o_auth_pin::GetOAuthPin) -> std::result::Result<operations::get_o_auth_pin::GetOAuthPinSuccess,operations::get_o_auth_pin::GetOAuthPinError> { operations::get_o_auth_pin::get_o_auth_pin(self,input).await }
    /// POST /playQueues. See [`operations::create_play_queue::create_play_queue`].
    pub async fn create_play_queue(&self,input:operations::create_play_queue::CreatePlayQueue) -> std::result::Result<operations::create_play_queue::CreatePlayQueueSuccess,operations::create_play_queue::CreatePlayQueueError> { operations::create_play_queue::create_play_queue(self,input).await }
    /// GET /playQueues/1. See [`operations::get_conversion_queue::get_conversion_queue`].
    pub async fn get_conversion_queue(&self,input:operations::get_conversion_queue::GetConversionQueue) -> std::result::Result<operations::get_conversion_queue::GetConversionQueueSuccess,operations::get_conversion_queue::GetConversionQueueError> { operations::get_conversion_queue::get_conversion_queue(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_conversion_queue_default(&self) -> std::result::Result<operations::get_conversion_queue::GetConversionQueueSuccess,operations::get_conversion_queue::GetConversionQueueError> { self.get_conversion_queue(operations::get_conversion_queue::GetConversionQueue::new()).await }
    /// GET /playQueues/{playQueueId}. See [`operations::get_play_queue::get_play_queue`].
    pub async fn get_play_queue(&self,input:operations::get_play_queue::GetPlayQueue) -> std::result::Result<operations::get_play_queue::GetPlayQueueSuccess,operations::get_play_queue::GetPlayQueueError> { operations::get_play_queue::get_play_queue(self,input).await }
    /// PUT /playQueues/{playQueueId}. See [`operations::add_to_play_queue::add_to_play_queue`].
    pub async fn add_to_play_queue(&self,input:operations::add_to_play_queue::AddToPlayQueue) -> std::result::Result<operations::add_to_play_queue::AddToPlayQueueSuccess,operations::add_to_play_queue::AddToPlayQueueError> { operations::add_to_play_queue::add_to_play_queue(self,input).await }
    /// DELETE /playQueues/{playQueueId}/items. See [`operations::clear_play_queue::clear_play_queue`].
    pub async fn clear_play_queue(&self,input:operations::clear_play_queue::ClearPlayQueue) -> std::result::Result<operations::clear_play_queue::ClearPlayQueueSuccess,operations::clear_play_queue::ClearPlayQueueError> { operations::clear_play_queue::clear_play_queue(self,input).await }
    /// DELETE /playQueues/{playQueueId}/items/{playQueueItemId}. See [`operations::delete_play_queue_item::delete_play_queue_item`].
    pub async fn delete_play_queue_item(&self,input:operations::delete_play_queue_item::DeletePlayQueueItem) -> std::result::Result<operations::delete_play_queue_item::DeletePlayQueueItemSuccess,operations::delete_play_queue_item::DeletePlayQueueItemError> { operations::delete_play_queue_item::delete_play_queue_item(self,input).await }
    /// PUT /playQueues/{playQueueId}/items/{playQueueItemId}/move. See [`operations::move_play_queue_item::move_play_queue_item`].
    pub async fn move_play_queue_item(&self,input:operations::move_play_queue_item::MovePlayQueueItem) -> std::result::Result<operations::move_play_queue_item::MovePlayQueueItemSuccess,operations::move_play_queue_item::MovePlayQueueItemError> { operations::move_play_queue_item::move_play_queue_item(self,input).await }
    /// PUT /playQueues/{playQueueId}/reset. See [`operations::reset_play_queue::reset_play_queue`].
    pub async fn reset_play_queue(&self,input:operations::reset_play_queue::ResetPlayQueue) -> std::result::Result<operations::reset_play_queue::ResetPlayQueueSuccess,operations::reset_play_queue::ResetPlayQueueError> { operations::reset_play_queue::reset_play_queue(self,input).await }
    /// PUT /playQueues/{playQueueId}/shuffle. See [`operations::shuffle::shuffle`].
    pub async fn shuffle(&self,input:operations::shuffle::Shuffle) -> std::result::Result<operations::shuffle::ShuffleSuccess,operations::shuffle::ShuffleError> { operations::shuffle::shuffle(self,input).await }
    /// PUT /playQueues/{playQueueId}/unshuffle. See [`operations::unshuffle::unshuffle`].
    pub async fn unshuffle(&self,input:operations::unshuffle::Unshuffle) -> std::result::Result<operations::unshuffle::UnshuffleSuccess,operations::unshuffle::UnshuffleError> { operations::unshuffle::unshuffle(self,input).await }
    /// POST /player/playback/audioStream. See [`operations::player_audio_stream::player_audio_stream`].
    pub async fn player_audio_stream(&self,input:operations::player_audio_stream::PlayerAudioStream) -> std::result::Result<operations::player_audio_stream::PlayerAudioStreamSuccess,operations::player_audio_stream::PlayerAudioStreamError> { operations::player_audio_stream::player_audio_stream(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_audio_stream_default(&self) -> std::result::Result<operations::player_audio_stream::PlayerAudioStreamSuccess,operations::player_audio_stream::PlayerAudioStreamError> { self.player_audio_stream(operations::player_audio_stream::PlayerAudioStream::new()).await }
    /// POST /player/playback/mute. See [`operations::player_mute::player_mute`].
    pub async fn player_mute(&self,input:operations::player_mute::PlayerMute) -> std::result::Result<operations::player_mute::PlayerMuteSuccess,operations::player_mute::PlayerMuteError> { operations::player_mute::player_mute(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_mute_default(&self) -> std::result::Result<operations::player_mute::PlayerMuteSuccess,operations::player_mute::PlayerMuteError> { self.player_mute(operations::player_mute::PlayerMute::new()).await }
    /// POST /player/playback/pause. See [`operations::player_pause::player_pause`].
    pub async fn player_pause(&self,input:operations::player_pause::PlayerPause) -> std::result::Result<operations::player_pause::PlayerPauseSuccess,operations::player_pause::PlayerPauseError> { operations::player_pause::player_pause(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_pause_default(&self) -> std::result::Result<operations::player_pause::PlayerPauseSuccess,operations::player_pause::PlayerPauseError> { self.player_pause(operations::player_pause::PlayerPause::new()).await }
    /// POST /player/playback/play. See [`operations::player_play::player_play`].
    pub async fn player_play(&self,input:operations::player_play::PlayerPlay) -> std::result::Result<operations::player_play::PlayerPlaySuccess,operations::player_play::PlayerPlayError> { operations::player_play::player_play(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_play_default(&self) -> std::result::Result<operations::player_play::PlayerPlaySuccess,operations::player_play::PlayerPlayError> { self.player_play(operations::player_play::PlayerPlay::new()).await }
    /// POST /player/playback/playMedia. See [`operations::player_play_media::player_play_media`].
    pub async fn player_play_media(&self,input:operations::player_play_media::PlayerPlayMedia) -> std::result::Result<operations::player_play_media::PlayerPlayMediaSuccess,operations::player_play_media::PlayerPlayMediaError> { operations::player_play_media::player_play_media(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_play_media_default(&self) -> std::result::Result<operations::player_play_media::PlayerPlayMediaSuccess,operations::player_play_media::PlayerPlayMediaError> { self.player_play_media(operations::player_play_media::PlayerPlayMedia::new()).await }
    /// POST /player/playback/refreshPlayQueue. See [`operations::player_refreshplayqueue::player_refreshplayqueue`].
    pub async fn player_refreshplayqueue(&self,input:operations::player_refreshplayqueue::PlayerRefreshplayqueue) -> std::result::Result<operations::player_refreshplayqueue::PlayerRefreshplayqueueSuccess,operations::player_refreshplayqueue::PlayerRefreshplayqueueError> { operations::player_refreshplayqueue::player_refreshplayqueue(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_refreshplayqueue_default(&self) -> std::result::Result<operations::player_refreshplayqueue::PlayerRefreshplayqueueSuccess,operations::player_refreshplayqueue::PlayerRefreshplayqueueError> { self.player_refreshplayqueue(operations::player_refreshplayqueue::PlayerRefreshplayqueue::new()).await }
    /// POST /player/playback/seek. See [`operations::player_seek::player_seek`].
    pub async fn player_seek(&self,input:operations::player_seek::PlayerSeek) -> std::result::Result<operations::player_seek::PlayerSeekSuccess,operations::player_seek::PlayerSeekError> { operations::player_seek::player_seek(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_seek_default(&self) -> std::result::Result<operations::player_seek::PlayerSeekSuccess,operations::player_seek::PlayerSeekError> { self.player_seek(operations::player_seek::PlayerSeek::new()).await }
    /// POST /player/playback/setParameters. See [`operations::player_set_parameters::player_set_parameters`].
    pub async fn player_set_parameters(&self,input:operations::player_set_parameters::PlayerSetParameters) -> std::result::Result<operations::player_set_parameters::PlayerSetParametersSuccess,operations::player_set_parameters::PlayerSetParametersError> { operations::player_set_parameters::player_set_parameters(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_set_parameters_default(&self) -> std::result::Result<operations::player_set_parameters::PlayerSetParametersSuccess,operations::player_set_parameters::PlayerSetParametersError> { self.player_set_parameters(operations::player_set_parameters::PlayerSetParameters::new()).await }
    /// POST /player/playback/setRating. See [`operations::player_set_rating::player_set_rating`].
    pub async fn player_set_rating(&self,input:operations::player_set_rating::PlayerSetRating) -> std::result::Result<operations::player_set_rating::PlayerSetRatingSuccess,operations::player_set_rating::PlayerSetRatingError> { operations::player_set_rating::player_set_rating(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_set_rating_default(&self) -> std::result::Result<operations::player_set_rating::PlayerSetRatingSuccess,operations::player_set_rating::PlayerSetRatingError> { self.player_set_rating(operations::player_set_rating::PlayerSetRating::new()).await }
    /// POST /player/playback/setState. See [`operations::player_set_state::player_set_state`].
    pub async fn player_set_state(&self,input:operations::player_set_state::PlayerSetState) -> std::result::Result<operations::player_set_state::PlayerSetStateSuccess,operations::player_set_state::PlayerSetStateError> { operations::player_set_state::player_set_state(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_set_state_default(&self) -> std::result::Result<operations::player_set_state::PlayerSetStateSuccess,operations::player_set_state::PlayerSetStateError> { self.player_set_state(operations::player_set_state::PlayerSetState::new()).await }
    /// POST /player/playback/setStreams. See [`operations::player_set_streams::player_set_streams`].
    pub async fn player_set_streams(&self,input:operations::player_set_streams::PlayerSetStreams) -> std::result::Result<operations::player_set_streams::PlayerSetStreamsSuccess,operations::player_set_streams::PlayerSetStreamsError> { operations::player_set_streams::player_set_streams(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_set_streams_default(&self) -> std::result::Result<operations::player_set_streams::PlayerSetStreamsSuccess,operations::player_set_streams::PlayerSetStreamsError> { self.player_set_streams(operations::player_set_streams::PlayerSetStreams::new()).await }
    /// POST /player/playback/setTextStream. See [`operations::player_set_text_stream::player_set_text_stream`].
    pub async fn player_set_text_stream(&self,input:operations::player_set_text_stream::PlayerSetTextStream) -> std::result::Result<operations::player_set_text_stream::PlayerSetTextStreamSuccess,operations::player_set_text_stream::PlayerSetTextStreamError> { operations::player_set_text_stream::player_set_text_stream(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_set_text_stream_default(&self) -> std::result::Result<operations::player_set_text_stream::PlayerSetTextStreamSuccess,operations::player_set_text_stream::PlayerSetTextStreamError> { self.player_set_text_stream(operations::player_set_text_stream::PlayerSetTextStream::new()).await }
    /// POST /player/playback/setViewOffset. See [`operations::player_set_view_offset::player_set_view_offset`].
    pub async fn player_set_view_offset(&self,input:operations::player_set_view_offset::PlayerSetViewOffset) -> std::result::Result<operations::player_set_view_offset::PlayerSetViewOffsetSuccess,operations::player_set_view_offset::PlayerSetViewOffsetError> { operations::player_set_view_offset::player_set_view_offset(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_set_view_offset_default(&self) -> std::result::Result<operations::player_set_view_offset::PlayerSetViewOffsetSuccess,operations::player_set_view_offset::PlayerSetViewOffsetError> { self.player_set_view_offset(operations::player_set_view_offset::PlayerSetViewOffset::new()).await }
    /// POST /player/playback/skipBy. See [`operations::player_skip_by::player_skip_by`].
    pub async fn player_skip_by(&self,input:operations::player_skip_by::PlayerSkipBy) -> std::result::Result<operations::player_skip_by::PlayerSkipBySuccess,operations::player_skip_by::PlayerSkipByError> { operations::player_skip_by::player_skip_by(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_skip_by_default(&self) -> std::result::Result<operations::player_skip_by::PlayerSkipBySuccess,operations::player_skip_by::PlayerSkipByError> { self.player_skip_by(operations::player_skip_by::PlayerSkipBy::new()).await }
    /// POST /player/playback/skipTo. See [`operations::player_skip_to::player_skip_to`].
    pub async fn player_skip_to(&self,input:operations::player_skip_to::PlayerSkipTo) -> std::result::Result<operations::player_skip_to::PlayerSkipToSuccess,operations::player_skip_to::PlayerSkipToError> { operations::player_skip_to::player_skip_to(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_skip_to_default(&self) -> std::result::Result<operations::player_skip_to::PlayerSkipToSuccess,operations::player_skip_to::PlayerSkipToError> { self.player_skip_to(operations::player_skip_to::PlayerSkipTo::new()).await }
    /// POST /player/playback/stepBack. See [`operations::player_stepback::player_stepback`].
    pub async fn player_stepback(&self,input:operations::player_stepback::PlayerStepback) -> std::result::Result<operations::player_stepback::PlayerStepbackSuccess,operations::player_stepback::PlayerStepbackError> { operations::player_stepback::player_stepback(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_stepback_default(&self) -> std::result::Result<operations::player_stepback::PlayerStepbackSuccess,operations::player_stepback::PlayerStepbackError> { self.player_stepback(operations::player_stepback::PlayerStepback::new()).await }
    /// POST /player/playback/stepForward. See [`operations::player_stepforward::player_stepforward`].
    pub async fn player_stepforward(&self,input:operations::player_stepforward::PlayerStepforward) -> std::result::Result<operations::player_stepforward::PlayerStepforwardSuccess,operations::player_stepforward::PlayerStepforwardError> { operations::player_stepforward::player_stepforward(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_stepforward_default(&self) -> std::result::Result<operations::player_stepforward::PlayerStepforwardSuccess,operations::player_stepforward::PlayerStepforwardError> { self.player_stepforward(operations::player_stepforward::PlayerStepforward::new()).await }
    /// POST /player/playback/stop. See [`operations::player_stop::player_stop`].
    pub async fn player_stop(&self,input:operations::player_stop::PlayerStop) -> std::result::Result<operations::player_stop::PlayerStopSuccess,operations::player_stop::PlayerStopError> { operations::player_stop::player_stop(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_stop_default(&self) -> std::result::Result<operations::player_stop::PlayerStopSuccess,operations::player_stop::PlayerStopError> { self.player_stop(operations::player_stop::PlayerStop::new()).await }
    /// POST /player/playback/subtitleStream. See [`operations::player_subtitle_stream::player_subtitle_stream`].
    pub async fn player_subtitle_stream(&self,input:operations::player_subtitle_stream::PlayerSubtitleStream) -> std::result::Result<operations::player_subtitle_stream::PlayerSubtitleStreamSuccess,operations::player_subtitle_stream::PlayerSubtitleStreamError> { operations::player_subtitle_stream::player_subtitle_stream(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_subtitle_stream_default(&self) -> std::result::Result<operations::player_subtitle_stream::PlayerSubtitleStreamSuccess,operations::player_subtitle_stream::PlayerSubtitleStreamError> { self.player_subtitle_stream(operations::player_subtitle_stream::PlayerSubtitleStream::new()).await }
    /// POST /player/playback/unmute. See [`operations::player_unmute::player_unmute`].
    pub async fn player_unmute(&self,input:operations::player_unmute::PlayerUnmute) -> std::result::Result<operations::player_unmute::PlayerUnmuteSuccess,operations::player_unmute::PlayerUnmuteError> { operations::player_unmute::player_unmute(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_unmute_default(&self) -> std::result::Result<operations::player_unmute::PlayerUnmuteSuccess,operations::player_unmute::PlayerUnmuteError> { self.player_unmute(operations::player_unmute::PlayerUnmute::new()).await }
    /// POST /player/playback/videoStream. See [`operations::player_video_stream::player_video_stream`].
    pub async fn player_video_stream(&self,input:operations::player_video_stream::PlayerVideoStream) -> std::result::Result<operations::player_video_stream::PlayerVideoStreamSuccess,operations::player_video_stream::PlayerVideoStreamError> { operations::player_video_stream::player_video_stream(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_video_stream_default(&self) -> std::result::Result<operations::player_video_stream::PlayerVideoStreamSuccess,operations::player_video_stream::PlayerVideoStreamError> { self.player_video_stream(operations::player_video_stream::PlayerVideoStream::new()).await }
    /// POST /player/playback/volume. See [`operations::player_volume::player_volume`].
    pub async fn player_volume(&self,input:operations::player_volume::PlayerVolume) -> std::result::Result<operations::player_volume::PlayerVolumeSuccess,operations::player_volume::PlayerVolumeError> { operations::player_volume::player_volume(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_volume_default(&self) -> std::result::Result<operations::player_volume::PlayerVolumeSuccess,operations::player_volume::PlayerVolumeError> { self.player_volume(operations::player_volume::PlayerVolume::new()).await }
    /// GET /player/resources. See [`operations::get_client_resources::get_client_resources`].
    pub async fn get_client_resources(&self,input:operations::get_client_resources::GetClientResources) -> std::result::Result<operations::get_client_resources::GetClientResourcesSuccess,operations::get_client_resources::GetClientResourcesError> { operations::get_client_resources::get_client_resources(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_client_resources_default(&self) -> std::result::Result<operations::get_client_resources::GetClientResourcesSuccess,operations::get_client_resources::GetClientResourcesError> { self.get_client_resources(operations::get_client_resources::GetClientResources::new()).await }
    /// GET /player/timeline/poll. See [`operations::player_poll_timeline::player_poll_timeline`].
    pub async fn player_poll_timeline(&self,input:operations::player_poll_timeline::PlayerPollTimeline) -> std::result::Result<operations::player_poll_timeline::PlayerPollTimelineSuccess,operations::player_poll_timeline::PlayerPollTimelineError> { operations::player_poll_timeline::player_poll_timeline(self,input).await }
    /// Call with every optional input absent.
    pub async fn player_poll_timeline_default(&self) -> std::result::Result<operations::player_poll_timeline::PlayerPollTimelineSuccess,operations::player_poll_timeline::PlayerPollTimelineError> { self.player_poll_timeline(operations::player_poll_timeline::PlayerPollTimeline::new()).await }
    /// GET /playlists. See [`operations::list_playlists::list_playlists`].
    pub async fn list_playlists(&self,input:operations::list_playlists::ListPlaylists) -> std::result::Result<operations::list_playlists::ListPlaylistsSuccess,operations::list_playlists::ListPlaylistsError> { operations::list_playlists::list_playlists(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_playlists_default(&self) -> std::result::Result<operations::list_playlists::ListPlaylistsSuccess,operations::list_playlists::ListPlaylistsError> { self.list_playlists(operations::list_playlists::ListPlaylists::new()).await }
    /// POST /playlists. See [`operations::create_playlist::create_playlist`].
    pub async fn create_playlist(&self,input:operations::create_playlist::CreatePlaylist) -> std::result::Result<operations::create_playlist::CreatePlaylistSuccess,operations::create_playlist::CreatePlaylistError> { operations::create_playlist::create_playlist(self,input).await }
    /// Call with every optional input absent.
    pub async fn create_playlist_default(&self) -> std::result::Result<operations::create_playlist::CreatePlaylistSuccess,operations::create_playlist::CreatePlaylistError> { self.create_playlist(operations::create_playlist::CreatePlaylist::new()).await }
    /// POST /playlists/upload. See [`operations::upload_playlist::upload_playlist`].
    pub async fn upload_playlist(&self,input:operations::upload_playlist::UploadPlaylist) -> std::result::Result<operations::upload_playlist::UploadPlaylistSuccess,operations::upload_playlist::UploadPlaylistError> { operations::upload_playlist::upload_playlist(self,input).await }
    /// Call with every optional input absent.
    pub async fn upload_playlist_default(&self) -> std::result::Result<operations::upload_playlist::UploadPlaylistSuccess,operations::upload_playlist::UploadPlaylistError> { self.upload_playlist(operations::upload_playlist::UploadPlaylist::new()).await }
    /// DELETE /playlists/{playlistId}. See [`operations::delete_playlist::delete_playlist`].
    pub async fn delete_playlist(&self,input:operations::delete_playlist::DeletePlaylist) -> std::result::Result<operations::delete_playlist::DeletePlaylistSuccess,operations::delete_playlist::DeletePlaylistError> { operations::delete_playlist::delete_playlist(self,input).await }
    /// GET /playlists/{playlistId}. See [`operations::get_playlist::get_playlist`].
    pub async fn get_playlist(&self,input:operations::get_playlist::GetPlaylist) -> std::result::Result<operations::get_playlist::GetPlaylistSuccess,operations::get_playlist::GetPlaylistError> { operations::get_playlist::get_playlist(self,input).await }
    /// PUT /playlists/{playlistId}. See [`operations::update_playlist::update_playlist`].
    pub async fn update_playlist(&self,input:operations::update_playlist::UpdatePlaylist) -> std::result::Result<operations::update_playlist::UpdatePlaylistSuccess,operations::update_playlist::UpdatePlaylistError> { operations::update_playlist::update_playlist(self,input).await }
    /// GET /playlists/{playlistId}/generators. See [`operations::get_playlist_generators::get_playlist_generators`].
    pub async fn get_playlist_generators(&self,input:operations::get_playlist_generators::GetPlaylistGenerators) -> std::result::Result<operations::get_playlist_generators::GetPlaylistGeneratorsSuccess,operations::get_playlist_generators::GetPlaylistGeneratorsError> { operations::get_playlist_generators::get_playlist_generators(self,input).await }
    /// DELETE /playlists/{playlistId}/items. See [`operations::clear_playlist_items::clear_playlist_items`].
    pub async fn clear_playlist_items(&self,input:operations::clear_playlist_items::ClearPlaylistItems) -> std::result::Result<operations::clear_playlist_items::ClearPlaylistItemsSuccess,operations::clear_playlist_items::ClearPlaylistItemsError> { operations::clear_playlist_items::clear_playlist_items(self,input).await }
    /// GET /playlists/{playlistId}/items. See [`operations::get_playlist_items::get_playlist_items`].
    pub async fn get_playlist_items(&self,input:operations::get_playlist_items::GetPlaylistItems) -> std::result::Result<operations::get_playlist_items::GetPlaylistItemsSuccess,operations::get_playlist_items::GetPlaylistItemsError> { operations::get_playlist_items::get_playlist_items(self,input).await }
    /// PUT /playlists/{playlistId}/items. See [`operations::add_playlist_items::add_playlist_items`].
    pub async fn add_playlist_items(&self,input:operations::add_playlist_items::AddPlaylistItems) -> std::result::Result<operations::add_playlist_items::AddPlaylistItemsSuccess,operations::add_playlist_items::AddPlaylistItemsError> { operations::add_playlist_items::add_playlist_items(self,input).await }
    /// DELETE /playlists/{playlistId}/items/{generatorId}. See [`operations::delete_playlist_item::delete_playlist_item`].
    pub async fn delete_playlist_item(&self,input:operations::delete_playlist_item::DeletePlaylistItem) -> std::result::Result<operations::delete_playlist_item::DeletePlaylistItemSuccess,operations::delete_playlist_item::DeletePlaylistItemError> { operations::delete_playlist_item::delete_playlist_item(self,input).await }
    /// GET /playlists/{playlistId}/items/{generatorId}. See [`operations::get_playlist_generator::get_playlist_generator`].
    pub async fn get_playlist_generator(&self,input:operations::get_playlist_generator::GetPlaylistGenerator) -> std::result::Result<operations::get_playlist_generator::GetPlaylistGeneratorSuccess,operations::get_playlist_generator::GetPlaylistGeneratorError> { operations::get_playlist_generator::get_playlist_generator(self,input).await }
    /// PUT /playlists/{playlistId}/items/{generatorId}. See [`operations::modify_playlist_generator::modify_playlist_generator`].
    pub async fn modify_playlist_generator(&self,input:operations::modify_playlist_generator::ModifyPlaylistGenerator) -> std::result::Result<operations::modify_playlist_generator::ModifyPlaylistGeneratorSuccess,operations::modify_playlist_generator::ModifyPlaylistGeneratorError> { operations::modify_playlist_generator::modify_playlist_generator(self,input).await }
    /// GET /playlists/{playlistId}/items/{generatorId}/items. See [`operations::get_playlist_generator_items::get_playlist_generator_items`].
    pub async fn get_playlist_generator_items(&self,input:operations::get_playlist_generator_items::GetPlaylistGeneratorItems) -> std::result::Result<operations::get_playlist_generator_items::GetPlaylistGeneratorItemsSuccess,operations::get_playlist_generator_items::GetPlaylistGeneratorItemsError> { operations::get_playlist_generator_items::get_playlist_generator_items(self,input).await }
    /// PUT /playlists/{playlistId}/items/{generatorId}/{metadataId}/{action}. See [`operations::refresh_playlist::refresh_playlist`].
    pub async fn refresh_playlist(&self,input:operations::refresh_playlist::RefreshPlaylist) -> std::result::Result<operations::refresh_playlist::RefreshPlaylistSuccess,operations::refresh_playlist::RefreshPlaylistError> { operations::refresh_playlist::refresh_playlist(self,input).await }
    /// PUT /playlists/{playlistId}/items/{playlistItemId}/move. See [`operations::move_playlist_item::move_playlist_item`].
    pub async fn move_playlist_item(&self,input:operations::move_playlist_item::MovePlaylistItem) -> std::result::Result<operations::move_playlist_item::MovePlaylistItemSuccess,operations::move_playlist_item::MovePlaylistItemError> { operations::move_playlist_item::move_playlist_item(self,input).await }
    /// GET /resources. See [`operations::get_server_resources::get_server_resources`].
    pub async fn get_server_resources(&self,input:operations::get_server_resources::GetServerResources) -> std::result::Result<operations::get_server_resources::GetServerResourcesSuccess,operations::get_server_resources::GetServerResourcesError> { operations::get_server_resources::get_server_resources(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_server_resources_default(&self) -> std::result::Result<operations::get_server_resources::GetServerResourcesSuccess,operations::get_server_resources::GetServerResourcesError> { self.get_server_resources(operations::get_server_resources::GetServerResources::new()).await }
    /// GET /security/resources. See [`operations::get_source_connection_information::get_source_connection_information`].
    pub async fn get_source_connection_information(&self,input:operations::get_source_connection_information::GetSourceConnectionInformation) -> std::result::Result<operations::get_source_connection_information::GetSourceConnectionInformationSuccess,operations::get_source_connection_information::GetSourceConnectionInformationError> { operations::get_source_connection_information::get_source_connection_information(self,input).await }
    /// POST /security/token. See [`operations::create_transient_token::create_transient_token`].
    pub async fn create_transient_token(&self,input:operations::create_transient_token::CreateTransientToken) -> std::result::Result<operations::create_transient_token::CreateTransientTokenSuccess,operations::create_transient_token::CreateTransientTokenError> { operations::create_transient_token::create_transient_token(self,input).await }
    /// GET /server. See [`operations::get_user_server::get_user_server`].
    pub async fn get_user_server(&self,input:operations::get_user_server::GetUserServer) -> std::result::Result<operations::get_user_server::GetUserServerSuccess,operations::get_user_server::GetUserServerError> { operations::get_user_server::get_user_server(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_user_server_default(&self) -> std::result::Result<operations::get_user_server::GetUserServerSuccess,operations::get_user_server::GetUserServerError> { self.get_user_server(operations::get_user_server::GetUserServer::new()).await }
    /// GET /servers. See [`operations::get_local_servers::get_local_servers`].
    pub async fn get_local_servers(&self,input:operations::get_local_servers::GetLocalServers) -> std::result::Result<operations::get_local_servers::GetLocalServersSuccess,operations::get_local_servers::GetLocalServersError> { operations::get_local_servers::get_local_servers(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_local_servers_default(&self) -> std::result::Result<operations::get_local_servers::GetLocalServersSuccess,operations::get_local_servers::GetLocalServersError> { self.get_local_servers(operations::get_local_servers::GetLocalServers::new()).await }
    /// GET /servers/{machineId}. See [`operations::get_server_details::get_server_details`].
    pub async fn get_server_details(&self,input:operations::get_server_details::GetServerDetails) -> std::result::Result<operations::get_server_details::GetServerDetailsSuccess,operations::get_server_details::GetServerDetailsError> { operations::get_server_details::get_server_details(self,input).await }
    /// POST /servers/{machineId}/shared_servers. See [`operations::share_server_legacy::share_server_legacy`].
    pub async fn share_server_legacy(&self,input:operations::share_server_legacy::ShareServerLegacy) -> std::result::Result<operations::share_server_legacy::ShareServerLegacySuccess,operations::share_server_legacy::ShareServerLegacyError> { operations::share_server_legacy::share_server_legacy(self,input).await }
    /// GET /server/access_tokens. See [`operations::get_server_access_tokens::get_server_access_tokens`].
    pub async fn get_server_access_tokens(&self,input:operations::get_server_access_tokens::GetServerAccessTokens) -> std::result::Result<operations::get_server_access_tokens::GetServerAccessTokensSuccess,operations::get_server_access_tokens::GetServerAccessTokensError> { operations::get_server_access_tokens::get_server_access_tokens(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_server_access_tokens_default(&self) -> std::result::Result<operations::get_server_access_tokens::GetServerAccessTokensSuccess,operations::get_server_access_tokens::GetServerAccessTokensError> { self.get_server_access_tokens(operations::get_server_access_tokens::GetServerAccessTokens::new()).await }
    /// GET /server/users/features. See [`operations::get_server_user_features::get_server_user_features`].
    pub async fn get_server_user_features(&self,input:operations::get_server_user_features::GetServerUserFeatures) -> std::result::Result<operations::get_server_user_features::GetServerUserFeaturesSuccess,operations::get_server_user_features::GetServerUserFeaturesError> { operations::get_server_user_features::get_server_user_features(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_server_user_features_default(&self) -> std::result::Result<operations::get_server_user_features::GetServerUserFeaturesSuccess,operations::get_server_user_features::GetServerUserFeaturesError> { self.get_server_user_features(operations::get_server_user_features::GetServerUserFeatures::new()).await }
    /// GET /services/browse. See [`operations::browse_filesystem::browse_filesystem`].
    pub async fn browse_filesystem(&self,input:operations::browse_filesystem::BrowseFilesystem) -> std::result::Result<operations::browse_filesystem::BrowseFilesystemSuccess,operations::browse_filesystem::BrowseFilesystemError> { operations::browse_filesystem::browse_filesystem(self,input).await }
    /// Call with every optional input absent.
    pub async fn browse_filesystem_default(&self) -> std::result::Result<operations::browse_filesystem::BrowseFilesystemSuccess,operations::browse_filesystem::BrowseFilesystemError> { self.browse_filesystem(operations::browse_filesystem::BrowseFilesystem::new()).await }
    /// GET /services/browse/{base64path}. See [`operations::browse_filesystem_path::browse_filesystem_path`].
    pub async fn browse_filesystem_path(&self,input:operations::browse_filesystem_path::BrowseFilesystemPath) -> std::result::Result<operations::browse_filesystem_path::BrowseFilesystemPathSuccess,operations::browse_filesystem_path::BrowseFilesystemPathError> { operations::browse_filesystem_path::browse_filesystem_path(self,input).await }
    /// GET /services/ultrablur/colors. See [`operations::get_colors::get_colors`].
    pub async fn get_colors(&self,input:operations::get_colors::GetColors) -> std::result::Result<operations::get_colors::GetColorsSuccess,operations::get_colors::GetColorsError> { operations::get_colors::get_colors(self,input).await }
    /// GET /services/ultrablur/image. See [`operations::get_image::get_image`].
    pub async fn get_image(&self,input:operations::get_image::GetImage) -> std::result::Result<operations::get_image::GetImageSuccess,operations::get_image::GetImageError> { operations::get_image::get_image(self,input).await }
    /// POST /shared_servers. See [`operations::share_server::share_server`].
    pub async fn share_server(&self,input:operations::share_server::ShareServer) -> std::result::Result<operations::share_server::ShareServerSuccess,operations::share_server::ShareServerError> { operations::share_server::share_server(self,input).await }
    /// Call with every optional input absent.
    pub async fn share_server_default(&self) -> std::result::Result<operations::share_server::ShareServerSuccess,operations::share_server::ShareServerError> { self.share_server(operations::share_server::ShareServer::new()).await }
    /// DELETE /sharings/{userId}. See [`operations::remove_share::remove_share`].
    pub async fn remove_share(&self,input:operations::remove_share::RemoveShare) -> std::result::Result<operations::remove_share::RemoveShareSuccess,operations::remove_share::RemoveShareError> { operations::remove_share::remove_share(self,input).await }
    /// PUT /sharings/{userId}. See [`operations::update_share::update_share`].
    pub async fn update_share(&self,input:operations::update_share::UpdateShare) -> std::result::Result<operations::update_share::UpdateShareSuccess,operations::update_share::UpdateShareError> { operations::update_share::update_share(self,input).await }
    /// GET /statistics/bandwidth. See [`operations::get_bandwidth_statistics::get_bandwidth_statistics`].
    pub async fn get_bandwidth_statistics(&self,input:operations::get_bandwidth_statistics::GetBandwidthStatistics) -> std::result::Result<operations::get_bandwidth_statistics::GetBandwidthStatisticsSuccess,operations::get_bandwidth_statistics::GetBandwidthStatisticsError> { operations::get_bandwidth_statistics::get_bandwidth_statistics(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_bandwidth_statistics_default(&self) -> std::result::Result<operations::get_bandwidth_statistics::GetBandwidthStatisticsSuccess,operations::get_bandwidth_statistics::GetBandwidthStatisticsError> { self.get_bandwidth_statistics(operations::get_bandwidth_statistics::GetBandwidthStatistics::new()).await }
    /// GET /statistics/resources. See [`operations::get_resource_statistics::get_resource_statistics`].
    pub async fn get_resource_statistics(&self,input:operations::get_resource_statistics::GetResourceStatistics) -> std::result::Result<operations::get_resource_statistics::GetResourceStatisticsSuccess,operations::get_resource_statistics::GetResourceStatisticsError> { operations::get_resource_statistics::get_resource_statistics(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_resource_statistics_default(&self) -> std::result::Result<operations::get_resource_statistics::GetResourceStatisticsSuccess,operations::get_resource_statistics::GetResourceStatisticsError> { self.get_resource_statistics(operations::get_resource_statistics::GetResourceStatistics::new()).await }
    /// GET /status/sessions. See [`operations::list_sessions::list_sessions`].
    pub async fn list_sessions(&self,input:operations::list_sessions::ListSessions) -> std::result::Result<operations::list_sessions::ListSessionsSuccess,operations::list_sessions::ListSessionsError> { operations::list_sessions::list_sessions(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_sessions_default(&self) -> std::result::Result<operations::list_sessions::ListSessionsSuccess,operations::list_sessions::ListSessionsError> { self.list_sessions(operations::list_sessions::ListSessions::new()).await }
    /// GET /status/sessions/background. See [`operations::get_background_tasks::get_background_tasks`].
    pub async fn get_background_tasks(&self,input:operations::get_background_tasks::GetBackgroundTasks) -> std::result::Result<operations::get_background_tasks::GetBackgroundTasksSuccess,operations::get_background_tasks::GetBackgroundTasksError> { operations::get_background_tasks::get_background_tasks(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_background_tasks_default(&self) -> std::result::Result<operations::get_background_tasks::GetBackgroundTasksSuccess,operations::get_background_tasks::GetBackgroundTasksError> { self.get_background_tasks(operations::get_background_tasks::GetBackgroundTasks::new()).await }
    /// GET /status/sessions/history/all. See [`operations::list_playback_history::list_playback_history`].
    pub async fn list_playback_history(&self,input:operations::list_playback_history::ListPlaybackHistory) -> std::result::Result<operations::list_playback_history::ListPlaybackHistorySuccess,operations::list_playback_history::ListPlaybackHistoryError> { operations::list_playback_history::list_playback_history(self,input).await }
    /// Call with every optional input absent.
    pub async fn list_playback_history_default(&self) -> std::result::Result<operations::list_playback_history::ListPlaybackHistorySuccess,operations::list_playback_history::ListPlaybackHistoryError> { self.list_playback_history(operations::list_playback_history::ListPlaybackHistory::new()).await }
    /// DELETE /status/sessions/history/{historyId}. See [`operations::delete_history::delete_history`].
    pub async fn delete_history(&self,input:operations::delete_history::DeleteHistory) -> std::result::Result<operations::delete_history::DeleteHistorySuccess,operations::delete_history::DeleteHistoryError> { operations::delete_history::delete_history(self,input).await }
    /// GET /status/sessions/history/{historyId}. See [`operations::get_history_item::get_history_item`].
    pub async fn get_history_item(&self,input:operations::get_history_item::GetHistoryItem) -> std::result::Result<operations::get_history_item::GetHistoryItemSuccess,operations::get_history_item::GetHistoryItemError> { operations::get_history_item::get_history_item(self,input).await }
    /// POST /status/sessions/terminate. See [`operations::terminate_session::terminate_session`].
    pub async fn terminate_session(&self,input:operations::terminate_session::TerminateSession) -> std::result::Result<operations::terminate_session::TerminateSessionSuccess,operations::terminate_session::TerminateSessionError> { operations::terminate_session::terminate_session(self,input).await }
    /// GET /system/agents. See [`operations::get_metadata_agents::get_metadata_agents`].
    pub async fn get_metadata_agents(&self,input:operations::get_metadata_agents::GetMetadataAgents) -> std::result::Result<operations::get_metadata_agents::GetMetadataAgentsSuccess,operations::get_metadata_agents::GetMetadataAgentsError> { operations::get_metadata_agents::get_metadata_agents(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_metadata_agents_default(&self) -> std::result::Result<operations::get_metadata_agents::GetMetadataAgentsSuccess,operations::get_metadata_agents::GetMetadataAgentsError> { self.get_metadata_agents(operations::get_metadata_agents::GetMetadataAgents::new()).await }
    /// GET /transcode/sessions. See [`operations::get_transcode_sessions::get_transcode_sessions`].
    pub async fn get_transcode_sessions(&self,input:operations::get_transcode_sessions::GetTranscodeSessions) -> std::result::Result<operations::get_transcode_sessions::GetTranscodeSessionsSuccess,operations::get_transcode_sessions::GetTranscodeSessionsError> { operations::get_transcode_sessions::get_transcode_sessions(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_transcode_sessions_default(&self) -> std::result::Result<operations::get_transcode_sessions::GetTranscodeSessionsSuccess,operations::get_transcode_sessions::GetTranscodeSessionsError> { self.get_transcode_sessions(operations::get_transcode_sessions::GetTranscodeSessions::new()).await }
    /// PUT /updater/apply. See [`operations::apply_updates::apply_updates`].
    pub async fn apply_updates(&self,input:operations::apply_updates::ApplyUpdates) -> std::result::Result<operations::apply_updates::ApplyUpdatesSuccess,operations::apply_updates::ApplyUpdatesError> { operations::apply_updates::apply_updates(self,input).await }
    /// Call with every optional input absent.
    pub async fn apply_updates_default(&self) -> std::result::Result<operations::apply_updates::ApplyUpdatesSuccess,operations::apply_updates::ApplyUpdatesError> { self.apply_updates(operations::apply_updates::ApplyUpdates::new()).await }
    /// PUT /updater/check. See [`operations::check_updates::check_updates`].
    pub async fn check_updates(&self,input:operations::check_updates::CheckUpdates) -> std::result::Result<operations::check_updates::CheckUpdatesSuccess,operations::check_updates::CheckUpdatesError> { operations::check_updates::check_updates(self,input).await }
    /// Call with every optional input absent.
    pub async fn check_updates_default(&self) -> std::result::Result<operations::check_updates::CheckUpdatesSuccess,operations::check_updates::CheckUpdatesError> { self.check_updates(operations::check_updates::CheckUpdates::new()).await }
    /// GET /updater/status. See [`operations::get_updates_status::get_updates_status`].
    pub async fn get_updates_status(&self,input:operations::get_updates_status::GetUpdatesStatus) -> std::result::Result<operations::get_updates_status::GetUpdatesStatusSuccess,operations::get_updates_status::GetUpdatesStatusError> { operations::get_updates_status::get_updates_status(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_updates_status_default(&self) -> std::result::Result<operations::get_updates_status::GetUpdatesStatusSuccess,operations::get_updates_status::GetUpdatesStatusError> { self.get_updates_status(operations::get_updates_status::GetUpdatesStatus::new()).await }
    /// GET /user. See [`operations::get_token_details::get_token_details`].
    pub async fn get_token_details(&self,input:operations::get_token_details::GetTokenDetails) -> std::result::Result<operations::get_token_details::GetTokenDetailsSuccess,operations::get_token_details::GetTokenDetailsError> { operations::get_token_details::get_token_details(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_token_details_default(&self) -> std::result::Result<operations::get_token_details::GetTokenDetailsSuccess,operations::get_token_details::GetTokenDetailsError> { self.get_token_details(operations::get_token_details::GetTokenDetails::new()).await }
    /// GET /users. See [`operations::get_users::get_users`].
    pub async fn get_users(&self,input:operations::get_users::GetUsers) -> std::result::Result<operations::get_users::GetUsersSuccess,operations::get_users::GetUsersError> { operations::get_users::get_users(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_users_default(&self) -> std::result::Result<operations::get_users::GetUsersSuccess,operations::get_users::GetUsersError> { self.get_users(operations::get_users::GetUsers::new()).await }
    /// GET /users/account.json. See [`operations::get_account_json::get_account_json`].
    pub async fn get_account_json(&self,input:operations::get_account_json::GetAccountJson) -> std::result::Result<operations::get_account_json::GetAccountJsonSuccess,operations::get_account_json::GetAccountJsonError> { operations::get_account_json::get_account_json(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_account_json_default(&self) -> std::result::Result<operations::get_account_json::GetAccountJsonSuccess,operations::get_account_json::GetAccountJsonError> { self.get_account_json(operations::get_account_json::GetAccountJson::new()).await }
    /// GET /users/account. See [`operations::get_account_xml::get_account_xml`].
    pub async fn get_account_xml(&self,input:operations::get_account_xml::GetAccountXml) -> std::result::Result<operations::get_account_xml::GetAccountXmlSuccess,operations::get_account_xml::GetAccountXmlError> { operations::get_account_xml::get_account_xml(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_account_xml_default(&self) -> std::result::Result<operations::get_account_xml::GetAccountXmlSuccess,operations::get_account_xml::GetAccountXmlError> { self.get_account_xml(operations::get_account_xml::GetAccountXml::new()).await }
    /// POST /users/password. See [`operations::change_password::change_password`].
    pub async fn change_password(&self,input:operations::change_password::ChangePassword) -> std::result::Result<operations::change_password::ChangePasswordSuccess,operations::change_password::ChangePasswordError> { operations::change_password::change_password(self,input).await }
    /// Call with every optional input absent.
    pub async fn change_password_default(&self) -> std::result::Result<operations::change_password::ChangePasswordSuccess,operations::change_password::ChangePasswordError> { self.change_password(operations::change_password::ChangePassword::new()).await }
    /// POST /users/signin. See [`operations::post_users_sign_in_data::post_users_sign_in_data`].
    pub async fn post_users_sign_in_data(&self,input:operations::post_users_sign_in_data::PostUsersSignInData) -> std::result::Result<operations::post_users_sign_in_data::PostUsersSignInDataSuccess,operations::post_users_sign_in_data::PostUsersSignInDataError> { operations::post_users_sign_in_data::post_users_sign_in_data(self,input).await }
    /// Call with every optional input absent.
    pub async fn post_users_sign_in_data_default(&self) -> std::result::Result<operations::post_users_sign_in_data::PostUsersSignInDataSuccess,operations::post_users_sign_in_data::PostUsersSignInDataError> { self.post_users_sign_in_data(operations::post_users_sign_in_data::PostUsersSignInData::new()).await }
    /// DELETE /users/signout. See [`operations::sign_out::sign_out`].
    pub async fn sign_out(&self,input:operations::sign_out::SignOut) -> std::result::Result<operations::sign_out::SignOutSuccess,operations::sign_out::SignOutError> { operations::sign_out::sign_out(self,input).await }
    /// Call with every optional input absent.
    pub async fn sign_out_default(&self) -> std::result::Result<operations::sign_out::SignOutSuccess,operations::sign_out::SignOutError> { self.sign_out(operations::sign_out::SignOut::new()).await }
    /// PUT /user/view_state_sync. See [`operations::update_view_state_sync::update_view_state_sync`].
    pub async fn update_view_state_sync(&self,input:operations::update_view_state_sync::UpdateViewStateSync) -> std::result::Result<operations::update_view_state_sync::UpdateViewStateSyncSuccess,operations::update_view_state_sync::UpdateViewStateSyncError> { operations::update_view_state_sync::update_view_state_sync(self,input).await }
    /// Call with every optional input absent.
    pub async fn update_view_state_sync_default(&self) -> std::result::Result<operations::update_view_state_sync::UpdateViewStateSyncSuccess,operations::update_view_state_sync::UpdateViewStateSyncError> { self.update_view_state_sync(operations::update_view_state_sync::UpdateViewStateSync::new()).await }
    /// GET /user/{uuid}/settings/opt_outs. See [`operations::get_user_opt_outs::get_user_opt_outs`].
    pub async fn get_user_opt_outs(&self,input:operations::get_user_opt_outs::GetUserOptOuts) -> std::result::Result<operations::get_user_opt_outs::GetUserOptOutsSuccess,operations::get_user_opt_outs::GetUserOptOutsError> { operations::get_user_opt_outs::get_user_opt_outs(self,input).await }
    /// GET /webhooks. See [`operations::get_webhooks::get_webhooks`].
    pub async fn get_webhooks(&self,input:operations::get_webhooks::GetWebhooks) -> std::result::Result<operations::get_webhooks::GetWebhooksSuccess,operations::get_webhooks::GetWebhooksError> { operations::get_webhooks::get_webhooks(self,input).await }
    /// Call with every optional input absent.
    pub async fn get_webhooks_default(&self) -> std::result::Result<operations::get_webhooks::GetWebhooksSuccess,operations::get_webhooks::GetWebhooksError> { self.get_webhooks(operations::get_webhooks::GetWebhooks::new()).await }
    /// POST /webhooks. See [`operations::add_webhook::add_webhook`].
    pub async fn add_webhook(&self,input:operations::add_webhook::AddWebhook) -> std::result::Result<operations::add_webhook::AddWebhookSuccess,operations::add_webhook::AddWebhookError> { operations::add_webhook::add_webhook(self,input).await }
    /// Call with every optional input absent.
    pub async fn add_webhook_default(&self) -> std::result::Result<operations::add_webhook::AddWebhookSuccess,operations::add_webhook::AddWebhookError> { self.add_webhook(operations::add_webhook::AddWebhook::new()).await }
    /// GET /{transcodeType}/:/transcode/universal/decision. See [`operations::make_decision::make_decision`].
    pub async fn make_decision(&self,input:operations::make_decision::MakeDecision) -> std::result::Result<operations::make_decision::MakeDecisionSuccess,operations::make_decision::MakeDecisionError> { operations::make_decision::make_decision(self,input).await }
    /// POST /{transcodeType}/:/transcode/universal/fallback. See [`operations::trigger_fallback::trigger_fallback`].
    pub async fn trigger_fallback(&self,input:operations::trigger_fallback::TriggerFallback) -> std::result::Result<operations::trigger_fallback::TriggerFallbackSuccess,operations::trigger_fallback::TriggerFallbackError> { operations::trigger_fallback::trigger_fallback(self,input).await }
    /// GET /{transcodeType}/:/transcode/universal/session/{sessionId}/{segmentId}.m4s. See [`operations::get_dash_segment::get_dash_segment`].
    pub async fn get_dash_segment(&self,input:operations::get_dash_segment::GetDashSegment) -> std::result::Result<operations::get_dash_segment::GetDashSegmentSuccess,operations::get_dash_segment::GetDashSegmentError> { operations::get_dash_segment::get_dash_segment(self,input).await }
    /// GET /{transcodeType}/:/transcode/universal/session/{sessionId}/{segmentId}.ts. See [`operations::get_hls_segment::get_hls_segment`].
    pub async fn get_hls_segment(&self,input:operations::get_hls_segment::GetHlsSegment) -> std::result::Result<operations::get_hls_segment::GetHlsSegmentSuccess,operations::get_hls_segment::GetHlsSegmentError> { operations::get_hls_segment::get_hls_segment(self,input).await }
    /// GET /{transcodeType}/:/transcode/universal/start.{extension}. See [`operations::start_transcode_session::start_transcode_session`].
    pub async fn start_transcode_session(&self,input:operations::start_transcode_session::StartTranscodeSession) -> std::result::Result<operations::start_transcode_session::StartTranscodeSessionSuccess,operations::start_transcode_session::StartTranscodeSessionError> { operations::start_transcode_session::start_transcode_session(self,input).await }
    /// GET /{transcodeType}/:/transcode/universal/subtitles. See [`operations::transcode_subtitles::transcode_subtitles`].
    pub async fn transcode_subtitles(&self,input:operations::transcode_subtitles::TranscodeSubtitles) -> std::result::Result<operations::transcode_subtitles::TranscodeSubtitlesSuccess,operations::transcode_subtitles::TranscodeSubtitlesError> { operations::transcode_subtitles::transcode_subtitles(self,input).await }
}
#[cfg(feature="reqwest-rustls")]
impl Client<reqwest_transport::ReqwestTransport> {
    /// Construct a caller-owned no-redirect reqwest/rustls client.
    pub fn with_reqwest(credentials:Credentials)->std::result::Result<Self,reqwest::Error>{Ok(Self::with_transport(reqwest_transport::ReqwestTransport::new()?,credentials))}
}
#[cfg(feature="http")]
mod credential_env;
#[cfg(feature="reqwest-rustls")]
#[doc="# First request\n\n```no_run\nuse plex_api::{Client,Credentials};\n\npub async fn first_request(api_key: String)->std::result::Result<(),Box<dyn std::error::Error>> {\n    let client=Client::with_reqwest(Credentials::token(api_key))?;\n    let response=client.get_sections_default().await?;\n    let _=response;\n    Ok(())\n}\n```"]
pub mod guide {}
