use reqwest::{Client as ReqwestClient, Method, Request, Url};
use thiserror::Error;

use crate::answer::Decision;
use crate::question::DecisionBasis;

static V1_SYSTEMONE_ENDPOINT: &'static str = "/v1/systemone";

#[derive(Debug)]
struct Config {
    api_key: String,
    url: Url,
    default_model: Option<String>,
    // timeout: f32,
    // default_headers: reqwest::header::HeaderMap,
}

impl Config {
    fn new(
        api_key: String,
        base_url: String,
        model: Option<String>,
        // timeout,
        // headers,
    ) -> Result<Self, ClientError> {
        let url = format!("{}{}", &base_url, V1_SYSTEMONE_ENDPOINT);

        Ok(Self {
            api_key: api_key,
            url: Url::parse(&url).map_err(|_| ClientError::UrlParseError)?,
            default_model: model,
        })
    }
}

#[derive(Debug)]
pub struct Client {
    config: Config,
    http_client: ReqwestClient,
}

impl Client {
    pub fn new(
        api_key: String,
        base_url: String,
        model: Option<String>,
        // retry_policy,
        // timeout,
        // headers,
        http_client: ReqwestClient,
    ) -> Result<Self, ClientError> {
        Ok(Self {
            config: Config::new(api_key, base_url, model)?,
            http_client: http_client,
        })
    }

    // def prepare_system_one(
    //     config: Config,
    //     state: JSONContent,
    //     questions: Mapping[str, Question],
    //     model: str | None,
    //     extra_body: Mapping[str, JSONValue | None] | None,
    //     timeout: float | httpx2.Timeout | None,
    //     headers: Mapping[str, str] | None,
    //     response_type: type[ResponseT],
    // ) -> Request[ResponseT]:
    //     body: dict[str, Any] = {
    //         "state": state,
    //         "model": config.default_model if model is None else model,
    //         "questions": normalize_questions(questions),
    //     }
    //     if extra_body is not None:
    //         body.update(extra_body)
    //     return prepare(config, "POST", SYSTEM_ONE_PATH, body, timeout, headers, response_type)
    fn prepare_decision(&self, decision_basis: DecisionBasis) -> reqwest::Result<Request> {
        self.http_client
            .request(Method::POST, self.config.url.as_str())
            .json(&decision_basis)
            .build()
    }

    pub async fn make_decision(
        &self,
        decision_basis: DecisionBasis,
    ) -> Result<Decision, ClientError> {
        let request = self.prepare_decision(decision_basis)?;
        let response = self.http_client.execute(request).await?;

        Decision::decode(response).await
    }
}

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("Failed to parse URL")]
    UrlParseError,
    #[error("Failed to handle request")]
    RequestError(#[from] reqwest::Error),
}
