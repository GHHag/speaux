use reqwest::{Client as ReqwestClient, Method, Request, Url, header::HeaderMap};
use thiserror::Error;

use crate::answer::Decision;
use crate::question::DecisionBasis;

static V1_SYSTEMONE_ENDPOINT: &str = "/v1/systemone";

struct Config {
    api_key: String,
    url: Url,
    default_model: &'static str,
}

impl Config {
    fn new(
        api_key: String,
        base_url: String,
        default_model: &'static str,
    ) -> Result<Self, ClientError> {
        let url = format!("{}{}", base_url, V1_SYSTEMONE_ENDPOINT);

        Ok(Self {
            api_key: api_key,
            url: Url::parse(&url).map_err(|_| ClientError::UrlParse)?,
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
        default_model: &'static str,
        http_client: ReqwestClient,
    ) -> Result<Self, ClientError> {
        Ok(Self {
            config: Config::new(api_key, base_url, default_model)?,
            http_client: http_client,
        })
    }

    fn prepare_decision(
        &self,
        mut decision_basis: DecisionBasis,
        extra_headers: Option<HeaderMap>,
    ) -> reqwest::Result<Request> {
        decision_basis.resolve_model(self.config.default_model);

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
        decision_basis: DecisionBasis,
        extra_headers: Option<HeaderMap>,
    ) -> Result<Decision, ClientError> {
        decision_basis.validate_decision_basis()?;

        let request = self.prepare_decision(decision_basis, extra_headers)?;
        let response = self.http_client.execute(request).await?;

        Decision::decode(response).await
    }
}

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("Failed to parse URL")]
    UrlParse,
    #[error("Failed to handle request")]
    Request(#[from] reqwest::Error),
    #[error("Bad format on decision basis")]
    Decision(String),
}
