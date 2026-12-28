//! Runtime-only environment credential snapshots. No import-time reads.

impl crate::Credentials {
    /// Snapshot mapped variables once. Missing, empty or non-Unicode values stay absent.
    /// Attachment validation and security alternatives are resolved by each operation.
    /// Explicit constructors never call this factory or merge environment defaults.
    #[must_use]
    pub fn from_env() -> Self {
        let value_0 = std::env::var("PLEX_TOKEN").ok().filter(|value| !value.is_empty());
        let mut credentials = Self::new();
        if let Some(value) = &value_0 {
            credentials = credentials.with_source_api_key(crate::http::Source { document: "file:///plex-api-spec.yaml", pointer: "/components/securitySchemes/token" }, value.clone());
        }
        credentials
    }
}

impl<T> crate::Client<T> {
    /// Construct a custom-transport client using one creation-time environment snapshot.
    /// Missing credentials are deferred to protected operations; anonymous calls remain usable.
    #[must_use]
    pub fn with_transport_from_env(transport: T) -> Self {
        Self::with_transport(transport, crate::Credentials::from_env())
    }
}

#[cfg(feature = "reqwest-rustls")]
impl crate::Client<crate::reqwest_transport::ReqwestTransport> {
    /// Snapshot configured environment variables and construct the standard reqwest client.
    ///
    /// # Errors
    /// Only transport initialization returns an error here. Missing credentials fail
    /// at a protected operation before HTTP using the existing source-linked SDK errors.
    ///
    /// ```no_run
    /// let _client = plex_api::Client::from_env()?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_env() -> Result<Self, reqwest::Error> {
        Self::with_reqwest(crate::Credentials::from_env())
    }
}
