use std::collections::HashMap;

use reqwest::Response;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Answer {
    Noul {
        // model_config: HashMap<String, serde_json::Value>
        noul: f32,
    },
    Choice {
        // model_config: HashMap<String, serde_json::Value>
        choice: String,
        confidence: f32,
        probabilities: HashMap<String, f32>,
    },
    Score {
        // model_config: HashMap<String, serde_json::Value>
        score: f32,
        confidence: f32,
        #[serde(deserialize_with = "u32_keys")]
        // legend: HashMap<String, Value>,
        legend: HashMap<u32, Value>,
        #[serde(deserialize_with = "u32_keys")]
        // probabilities: HashMap<String, f32>,
        probabilities: HashMap<u32, f32>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
struct Usage {
    // model_config: HashMap<String, serde_json::Value>
    input_tokens: Option<u32>,
    output_tokens: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Decision {
    model: String,
    usage: Usage,
    answers: HashMap<String, Answer>,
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
    pub async fn decode(response: Response) -> Result<Decision, String> {
        response
            .json::<Decision>()
            .await
            .map_err(|e| format!("failed to decode response: {e}"))
    }
}
