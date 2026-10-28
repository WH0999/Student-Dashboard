//! Reusable Rapla HTTP client.

use reqwest::Client;

use crate::lectures::lecture::Lecture;

/// Base URL of the Rapla service.
pub const URL: &str = "https://api.dhbw.app/rapla";

/// Reusable HTTP client for retrieving Rapla lecture events.
#[derive(Clone, Default)]
pub struct RaplaClient {
    client: Client,
}

impl RaplaClient {
    /// Creates a reusable client with the default HTTP configuration.
    pub fn new() -> Self {
        Self::default()
    }

    /// Fetches current and archived events for a Rapla course identifier.
    ///
    /// # Errors
    ///
    /// Returns a request, upstream HTTP status or response deserialization error.
    pub async fn lectures(&self, course: &str) -> Result<Vec<Lecture>, reqwest::Error> {
        let url = format!("{URL}/lectures/{course}/events");

        self.client
            .get(url)
            .query(&[("archived", "true")])
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<Lecture>>()
            .await
    }
}
