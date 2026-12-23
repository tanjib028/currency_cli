use anyhow::{bail, Context, Result};
use chrono::NaiveDate;
use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;

const BASE_URL: &str = "https://api.frankfurter.dev/v2";
/// Overrides `BASE_URL`; used by the integration tests to reach a fake API.
const BASE_URL_VAR: &str = "CURRENCY_CLI_API_URL";

/// The rate between two currencies on a date.
#[derive(Debug, Deserialize)]
pub struct Rate {
    pub rate: f64,
    pub date: String,
}

#[derive(Debug, Deserialize)]
struct Currency {
    iso_code: String,
    name: String,
}

pub struct RatesApi {
    client: Client,
    base_url: String,
}

impl RatesApi {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .user_agent(concat!("currency-cli/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;
        let base_url = std::env::var(BASE_URL_VAR).unwrap_or_else(|_| BASE_URL.to_string());
        Ok(Self { client, base_url })
    }

    /// The rate on `date`, or the latest rate when it is `None`.
    pub async fn rate(&self, from: &str, to: &str, date: Option<NaiveDate>) -> Result<Rate> {
        let query: Vec<_> = date.iter().map(|d| ("date", d.to_string())).collect();
        self.get(&format!("rate/{from}/{to}"), &query)
            .await
            .with_context(|| match date {
                Some(date) => format!("No {from} to {to} rate for {date}"),
                None => format!("No {from} to {to} rate"),
            })
    }

    /// Currency codes and their names, sorted by code.
    pub async fn currencies(&self) -> Result<BTreeMap<String, String>> {
        let currencies: Vec<Currency> = self.get("currencies", &[]).await?;
        Ok(currencies.into_iter().map(|c| (c.iso_code, c.name)).collect())
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        let resp = self
            .client
            .get(format!("{}/{path}", self.base_url))
            .query(query)
            .send()
            .await
            .context("Could not reach the exchange rate API")?;
        let status = resp.status();
        let body = resp.text().await.context("Could not read the API response")?;
        if !status.is_success() {
            let json: Option<Value> = serde_json::from_str(&body).ok();
            match json.as_ref().and_then(|j| j["message"].as_str()) {
                Some(message) => bail!("API error: {status}: {message}"),
                None => bail!("API error: {status}"),
            }
        }
        serde_json::from_str(&body).context("The API returned an unexpected response")
    }
}
