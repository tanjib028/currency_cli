use anyhow::{anyhow, bail, Context, Result};
use chrono::NaiveDate;
use reqwest::Client;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;

const BASE_URL: &str = "https://api.apilayer.com/exchangerates_data";
/// Overrides `BASE_URL`; used by the integration tests to reach a fake API.
const BASE_URL_VAR: &str = "CURRENCY_CLI_API_URL";
const API_KEY_VAR: &str = "APILAYER_API_KEY";

#[derive(Debug, Deserialize)]
pub struct Conversion {
    pub result: f64,
    #[serde(default)]
    pub date: String,
    pub info: Option<Info>,
}

#[derive(Debug, Deserialize)]
pub struct Info {
    pub rate: f64,
}

#[derive(Debug, Deserialize)]
struct Symbols {
    symbols: BTreeMap<String, String>,
}

pub struct RatesApi {
    client: Client,
    base_url: String,
    api_key: String,
}

impl RatesApi {
    pub fn new() -> Result<Self> {
        let api_key = std::env::var(API_KEY_VAR)
            .ok()
            .map(|key| key.trim().to_string())
            .filter(|key| !key.is_empty())
            .with_context(|| {
                format!("Set the {API_KEY_VAR} environment variable to your apilayer API key")
            })?;
        let client = Client::builder()
            .user_agent(concat!("currency-cli/", env!("CARGO_PKG_VERSION")))
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to create HTTP client")?;
        let base_url = std::env::var(BASE_URL_VAR).unwrap_or_else(|_| BASE_URL.to_string());
        Ok(Self { client, base_url, api_key })
    }

    /// Convert an amount, using the rate on `date` or the latest rate when it is `None`.
    pub async fn convert(
        &self,
        amount: f64,
        from: &str,
        to: &str,
        date: Option<NaiveDate>,
    ) -> Result<Conversion> {
        let mut query = vec![
            ("from", from.to_string()),
            ("to", to.to_string()),
            ("amount", amount.to_string()),
        ];
        if let Some(date) = date {
            query.push(("date", date.to_string()));
        }
        self.get("convert", &query).await
    }

    /// Currency codes and their names, sorted by code.
    pub async fn symbols(&self) -> Result<BTreeMap<String, String>> {
        Ok(self.get::<Symbols>("symbols", &[]).await?.symbols)
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        let resp = self
            .client
            .get(format!("{}/{path}", self.base_url))
            .query(query)
            .header("apikey", &self.api_key)
            .send()
            .await
            .context("Could not reach the exchange rate API")?;
        let status = resp.status();
        let body = resp.text().await.context("Could not read the API response")?;
        let json: Option<Value> = serde_json::from_str(&body).ok();

        if !status.is_success() {
            let detail = json.as_ref().and_then(error_detail);
            return Err(match detail {
                Some(detail) => anyhow!("API error: {status}: {detail}"),
                None => anyhow!("API error: {status}"),
            });
        }
        let json = json.context("The API returned an invalid response")?;
        // The API can report a failure in the body of a 200 response.
        if json.get("success").and_then(Value::as_bool) == Some(false) {
            let detail = error_detail(&json).unwrap_or_else(|| "request failed".to_string());
            bail!("API error: {detail}");
        }
        serde_json::from_value(json).context("The API returned an unexpected response")
    }
}

/// Find the human-readable message, or failing that the code, in an API error body.
fn error_detail(body: &Value) -> Option<String> {
    let error = body.get("error").unwrap_or(body);
    ["message", "info", "type", "code"]
        .iter()
        .find_map(|key| error.get(key))
        .or(Some(error).filter(|e| e.is_string()))
        .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
}
