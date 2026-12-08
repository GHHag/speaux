use reqwest::{Client as ReqwestClient, Method, Request, Url};

use crate::answer::Decision;
use crate::question::DecisionBasis;

#[derive(Debug)]
struct Config {
    api_key: String,
    base_url: String,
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
    ) -> Self {
        Self {
            api_key: api_key,
            base_url: base_url,
            default_model: model,
        }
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
    ) -> Self {
        Self {
            config: Config::new(api_key, base_url, model),
            http_client: http_client,
        }
    }

    fn prepare_decision(&self, decision_basis: DecisionBasis) -> reqwest::Result<Request> {
        let url = Url::parse(&self.config.base_url).unwrap();
        let url = format!("{}v1/systemone", url);
        self.http_client
            .request(Method::POST, url)
            .json(&decision_basis)
            .build()
    }

    pub async fn make_decision(&self, decision_basis: DecisionBasis) -> Result<Decision, String> {
        let request = self.prepare_decision(decision_basis).unwrap();
        let response = match self.http_client.execute(request).await {
            Ok(response) => response,
            Err(err) => return Err(format!("error while making decision {}", err)),
        };

        Decision::decode(response).await
    }
}
