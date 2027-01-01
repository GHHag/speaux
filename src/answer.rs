use std::collections::HashMap;

use reqwest::Response;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::client::ClientError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Answer {
    Noul {
        noul: f32,
    },
    Choice {
        choice: String,
        confidence: f32,
        probabilities: HashMap<String, f32>,
    },
    Score {
        score: f32,
        confidence: f32,
        #[serde(deserialize_with = "u32_keys")]
        legend: HashMap<u32, Value>,
        #[serde(deserialize_with = "u32_keys")]
        probabilities: HashMap<u32, f32>,
    },
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usage {
    pub input_tokens: Option<u32>,
    pub output_tokens: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Decision {
    pub model: String,
    pub usage: Usage,
    pub answers: HashMap<String, Answer>,
}

fn u32_keys<'a, D, V>(deserializer: D) -> Result<HashMap<u32, V>, D::Error>
where
    D: Deserializer<'a>,
    V: Deserialize<'a>,
{
    HashMap::<String, V>::deserialize(deserializer)?
        .into_iter()
        .map(|(k, v)| {
            k.parse::<u32>()
                .map(|k| (k, v))
                .map_err(serde::de::Error::custom)
        })
        .collect()
}

impl Decision {
    pub(crate) async fn decode(response: Response) -> Result<Decision, ClientError> {
        response
            .json::<Decision>()
            .await
            .map_err(ClientError::Request)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct Model {
    pub name: String,
    pub description: Option<String>,
    pub release_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ModelList {
    pub models: Vec<Model>,
}
