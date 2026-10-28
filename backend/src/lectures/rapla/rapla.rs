use reqwest::Client;

use crate::lectures::lecture::Lecture;

pub const URL: &str = "https://api.dhbw.app/rapla";

#[derive(Clone)]
pub struct RaplaClient {
    client: Client,
}

impl RaplaClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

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
