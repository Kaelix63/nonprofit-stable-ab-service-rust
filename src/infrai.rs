use reqwest::{header, Client, Method, StatusCode};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use std::fmt::{Display, Formatter};
use std::time::Duration;

const BASE_URL: &str = "https://api.infrai.cc";

#[derive(Debug, Clone, Deserialize)]
pub struct EnvelopeMetadata {
    #[serde(flatten)]
    pub extra: Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EnvelopeError {
    pub code: Option<String>,
    pub message: Option<String>,
    pub hint: Option<String>,
    #[serde(flatten)]
    pub extra: Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Envelope<T> {
    pub ok: bool,
    pub data: Option<T>,
    pub error: Option<EnvelopeError>,
    pub metadata: Option<EnvelopeMetadata>,
}

#[derive(Debug)]
pub enum InfraiError {
    MissingApiKey,
    Http(reqwest::Error),
    Decode(reqwest::Error),
    Api {
        status: StatusCode,
        error: EnvelopeError,
        metadata: Option<EnvelopeMetadata>,
    },
}

impl Display for InfraiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingApiKey => write!(f, "INFRAI_API_KEY is not set"),
            Self::Http(err) => write!(f, "http error: {err}"),
            Self::Decode(err) => write!(f, "decode error: {err}"),
            Self::Api { status, error, .. } => {
                let code = error.code.as_deref().unwrap_or("unknown");
                let message = error.message.as_deref().unwrap_or("api error");
                write!(f, "api error {status}: {code} {message}")
            }
        }
    }
}

impl std::error::Error for InfraiError {}

#[derive(Debug, Deserialize)]
pub struct FlagValueData {
    #[serde(default)]
    pub default_value: Value,
}

#[derive(Debug, Deserialize)]
pub struct AuthUserData {
    pub email: Option<String>,
    pub name: Option<String>,
    #[serde(flatten)]
    pub extra: Value,
}

#[derive(Debug, Serialize)]
pub struct MetricReportBody<'a> {
    pub name: &'a str,
    pub value: f64,
    pub r#type: &'a str,
    pub tags: Value,
}

#[derive(Clone)]
pub struct InfraiClient {
    client: Client,
    api_key: String,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let api_key = env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingApiKey)?;
        Ok(Self::new(api_key))
    }

    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
                .expect("client should build"),
            api_key,
        }
    }

    async fn send<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T, InfraiError> {
        let url = format!("{BASE_URL}{path}");
        let mut attempt = 0u32;
        let mut backoff = Duration::from_millis(250);

        loop {
            let mut request = self
                .client
                .request(method.clone(), &url)
                .header(header::AUTHORIZATION, format!("Bearer {}", self.api_key));

            if let Some(payload) = body {
                request = request.json(payload);
            }

            let response = request.send().await.map_err(InfraiError::Http)?;
            let status = response.status();
            let headers = response.headers().clone();
            let envelope: Envelope<T> = response.json().await.map_err(InfraiError::Decode)?;

            if envelope.ok {
                return envelope.data.ok_or_else(|| InfraiError::Api {
                    status,
                    error: EnvelopeError {
                        code: Some("missing_data".to_string()),
                        message: Some("response envelope had no data".to_string()),
                        hint: None,
                        extra: Value::Null,
                    },
                    metadata: envelope.metadata,
                });
            }

            if status == StatusCode::TOO_MANY_REQUESTS && attempt < 3 {
                let retry_after = headers
                    .get(header::RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .map(Duration::from_secs)
                    .unwrap_or(backoff);
                tokio::time::sleep(retry_after).await;
                attempt += 1;
                backoff *= 2;
                continue;
            }

            return Err(InfraiError::Api {
                status,
                error: envelope.error.unwrap_or(EnvelopeError {
                    code: Some("unknown".to_string()),
                    message: Some("request failed".to_string()),
                    hint: None,
                    extra: Value::Null,
                }),
                metadata: envelope.metadata,
            });
        }
    }

    pub async fn flags_get_value(&self, key: &str) -> Result<FlagValueData, InfraiError> {
        self.send(Method::GET, &format!("/v1/flags/get_value/{key}"), Option::<&()>::None)
            .await
    }

    pub async fn auth_user_get(&self, user_id: &str) -> Result<AuthUserData, InfraiError> {
        self.send(Method::GET, &format!("/v1/auth/user/get/{user_id}"), Option::<&()>::None)
            .await
    }

    pub async fn metrics_report(&self, body: &MetricReportBody<'_>) -> Result<Value, InfraiError> {
        self.send(Method::POST, "/v1/metrics/report", Some(body)).await
    }
}

pub struct FlagsNamespace<'a> {
    client: &'a InfraiClient,
}

impl<'a> FlagsNamespace<'a> {
    pub async fn get_value(&self, key: &str) -> Result<FlagValueData, InfraiError> {
        self.client.flags_get_value(key).await
    }
}

pub struct AuthUserNamespace<'a> {
    client: &'a InfraiClient,
}

impl<'a> AuthUserNamespace<'a> {
    pub async fn get(&self, user_id: &str) -> Result<AuthUserData, InfraiError> {
        self.client.auth_user_get(user_id).await
    }
}

pub struct MetricsNamespace<'a> {
    client: &'a InfraiClient,
}

impl<'a> MetricsNamespace<'a> {
    pub async fn report(&self, body: &MetricReportBody<'_>) -> Result<Value, InfraiError> {
        self.client.metrics_report(body).await
    }
}

pub struct InfraiNamespaces<'a> {
    pub flags: FlagsNamespace<'a>,
    pub auth_user: AuthUserNamespace<'a>,
    pub metrics: MetricsNamespace<'a>,
}

impl InfraiClient {
    pub fn infrai(&self) -> InfraiNamespaces<'_> {
        InfraiNamespaces {
            flags: FlagsNamespace { client: self },
            auth_user: AuthUserNamespace { client: self },
            metrics: MetricsNamespace { client: self },
        }
    }
}
