use reqwest::StatusCode;
use reqwest::{Client as ReqwestClient, Method, Request, Url, header::HeaderMap};
use thiserror::Error;

use crate::answer::Decision;
use crate::question::{DecisionBasis, ValidationError};

static V1_SYSTEMONE_ENDPOINT: &str = "/v1/systemone";
static V1_MODELS_ENDPOINT: &str = "/v1/models";

pub(crate) struct Config {
    api_key: String,
    url: Url,
    models_url: Url,
    pub default_model: String,
}

impl Config {
    fn new(api_key: String, base_url: String, default_model: String) -> Result<Self, ClientError> {
        let url = format!("{}{}", base_url, V1_SYSTEMONE_ENDPOINT);
        let models_url = format!("{}{}", base_url, V1_MODELS_ENDPOINT);

        Ok(Self {
            api_key: api_key,
            url: Url::parse(&url).map_err(|_| ClientError::UrlParse)?,
            models_url: Url::parse(&models_url).map_err(|_| ClientError::UrlParse)?,
            default_model: default_model,
        })
    }
}

pub struct Client {
    config: Config,
    http_client: ReqwestClient,
}

impl Client {
    pub fn new(
        api_key: String,
        base_url: String,
        default_model: String,
        http_client: ReqwestClient,
    ) -> Result<Self, ClientError> {
        Ok(Self {
            config: Config::new(api_key, base_url, default_model)?,
            http_client: http_client,
        })
    }

    pub async fn models(&self) -> Result<reqwest::Response, ClientError> {
        let request = self
            .http_client
            .request(Method::GET, self.config.models_url.as_str())
            .build()?;

        let response = self.http_client.execute(request).await?;

        let status = response.status();
        if !status.is_success() {
            let header_map = response.headers().clone();
            let body = response.text().await?;
            return Err(ClientError::API {
                status: status,
                header_map: header_map,
                body: body,
            });
        }

        Ok(response)
    }

    fn prepare_decision<'a>(
        &'a self,
        mut decision_basis: DecisionBasis<'a>,
        extra_headers: Option<HeaderMap>,
    ) -> reqwest::Result<Request> {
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

        request_builder.build()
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
            let header_map = response.headers().clone();
            let body = response.text().await?;
            return Err(ClientError::API {
                status: status,
                header_map: header_map,
                body: body,
            });
        }

        Decision::decode(response).await
    }
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientError {
    #[error("Failed to parse URL")]
    UrlParse,

    #[error("Failed to handle request")]
    Request(#[from] reqwest::Error),

    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("Failed to communicate with API")]
    API {
        status: StatusCode,
        header_map: HeaderMap,
        body: String,
    },
}
