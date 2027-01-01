#[cfg(feature = "zstd")]
use reqwest::{Body, header::CONTENT_ENCODING};
use reqwest::{
    Client as ReqwestClient, Method, Request, StatusCode, Url,
    header::{AUTHORIZATION, HeaderMap, HeaderValue},
};
use thiserror::Error;

use crate::answer::{Decision, ModelList};
use crate::question::{DecisionBasis, ValidationError};

static V1_SYSTEMONE_ENDPOINT: &str = "/v1/systemone";
static V1_MODELS_ENDPOINT: &str = "/v1/models";

#[derive(Clone)]
struct Config {
    url: Url,
    models_url: Url,
    pub default_model: String,
    authorization: Option<HeaderValue>,
}

impl Config {
    fn new(base_url: String, default_model: String) -> Result<Self, ClientError> {
        let base_url = base_url.trim_end_matches('/');
        let url = format!("{}{}", base_url, V1_SYSTEMONE_ENDPOINT);
        let models_url = format!("{}{}", base_url, V1_MODELS_ENDPOINT);

        Ok(Self {
            url: Url::parse(&url).map_err(|_| ClientError::UrlParse)?,
            models_url: Url::parse(&models_url).map_err(|_| ClientError::UrlParse)?,
            default_model: default_model,
            authorization: None,
        })
    }
}

#[derive(Clone)]
pub struct Client {
    config: Config,
    http_client: ReqwestClient,
    #[cfg(feature = "zstd")]
    compress_requests: bool,
}

impl Client {
    pub fn new(
        base_url: String,
        default_model: String,
        http_client: ReqwestClient,
    ) -> Result<Self, ClientError> {
        Ok(Self {
            config: Config::new(base_url, default_model)?,
            http_client: http_client,
            #[cfg(feature = "zstd")]
            compress_requests: false,
        })
    }

    #[cfg(feature = "zstd")]
    pub fn with_zstd_compression(mut self) -> Self {
        self.compress_requests = true;

        self
    }

    pub fn with_api_key(mut self, api_key: &str) -> Result<Self, ClientError> {
        let api_key = api_key.trim();
        if api_key.is_empty() || !api_key.chars().all(|c| c.is_ascii_graphic()) {
            return Err(ClientError::InvalidAPIKey);
        }

        let mut value = HeaderValue::from_str(&format!("Bearer {api_key}"))
            .map_err(|_| ClientError::InvalidAPIKey)?;
        value.set_sensitive(true);
        self.config.authorization = Some(value);

        Ok(self)
    }

    fn set_authorization(&self, request: &mut Request) {
        if let Some(authorization) = &self.config.authorization {
            request
                .headers_mut()
                .insert(AUTHORIZATION, authorization.clone());
        }
    }

    pub async fn models(&self) -> Result<ModelList, ClientError> {
        let mut request = self
            .http_client
            .request(Method::GET, self.config.models_url.as_str())
            .build()?;

        self.set_authorization(&mut request);

        let response = self.http_client.execute(request).await?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await?;
            return Err(ClientError::API {
                status: status,
                body: body,
            });
        }

        Ok(response.json::<ModelList>().await?)
    }

    fn prepare_decision<'a>(
        &'a self,
        mut decision_basis: DecisionBasis<'a>,
        extra_headers: Option<HeaderMap>,
    ) -> Result<Request, ClientError> {
        if decision_basis.model.is_none() {
            decision_basis.model = Some(&self.config.default_model);
        }

        let mut request_builder = self
            .http_client
            .request(Method::POST, self.config.url.as_str())
            .json(&decision_basis);

        if let Some(extra_headers) = extra_headers {
            request_builder = request_builder.headers(extra_headers);
        }

        let mut request = request_builder.build()?;
        self.set_authorization(&mut request);

        #[cfg(feature = "zstd")]
        if self.compress_requests {
            compress(&mut request)?;
        }

        Ok(request)
    }

    pub async fn make_decision(
        &self,
        decision_basis: DecisionBasis<'_>,
        extra_headers: Option<HeaderMap>,
    ) -> Result<Decision, ClientError> {
        decision_basis.validate()?;

        let request = self.prepare_decision(decision_basis, extra_headers)?;
        let response = self.http_client.execute(request).await?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await?;
            return Err(ClientError::API {
                status: status,
                body: body,
            });
        }

        Decision::decode(response).await
    }
}

#[cfg(feature = "zstd")]
fn compress(request: &mut Request) -> Result<(), ClientError> {
    let Some(bytes) = request.body().and_then(Body::as_bytes) else {
        return Ok(());
    };

    if bytes.len() < 1024 {
        return Ok(());
    }

    let compressed = zstd::encode_all(bytes, 0)?;
    *request.body_mut() = Some(compressed.into());
    request
        .headers_mut()
        .insert(CONTENT_ENCODING, HeaderValue::from_static("zstd"));

    Ok(())
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientError {
    #[error("Failed to parse URL")]
    UrlParse,

    #[error("Request failed: {0}")]
    Request(#[from] reqwest::Error),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("API error - status: {status}, body {body}")]
    API { status: StatusCode, body: String },

    #[cfg(feature = "zstd")]
    #[error("Failed to compress request: {0}")]
    Compression(#[from] std::io::Error),

    #[error("Invalid API key")]
    InvalidAPIKey,
}
