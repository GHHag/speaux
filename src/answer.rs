use std::collections::HashMap;

use reqwest::Response;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::client::ClientError;

// Attribute	                            JSON shape for Score
// (none), externally tagged (default)	    {"score": {"score": 1.25, "confidence": ...}}
// tag = "type", internally tagged	        {"type": "score", "score": 1.25, "confidence": ...}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Answer {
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
    // TODO: The fields legend and probabilities should have all the same corresponding keys
    Score {
        // model_config: HashMap<String, serde_json::Value>
        score: f32,
        confidence: f32,
        #[serde(deserialize_with = "u32_keys")]
        legend: HashMap<u32, Value>,
        #[serde(deserialize_with = "u32_keys")]
        probabilities: HashMap<u32, f32>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Usage {
    // model_config: HashMap<String, serde_json::Value>
    input_tokens: Option<u32>,
    output_tokens: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Decision {
    model: String,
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
    /*
    Ok(
        Object {
            "answers": Object {
                "billing": Object {
                    "noul": Number(0.9142055331124366),
                    "type": String("noul")
                },
                "frustration": Object {
                    "confidence": Number(0.39885892815959856),
                    "legend": Object {
                        "0": String("Calm, just stating facts"),
                        "1": String("Frustrated but civil"),
                        "2": String("Very angry, strong language")
                    },
                    "probabilities": Object {
                        "0": Number(0.07351387238312988),
                        "1": Number(0.5992392854397324),
                        "2": Number(0.3272468421771377)
                    },
                    "score": Number(1.2537329697940076),
                    "type": String("score")
                },
                "tone": Object {
                    "choice": String("angry"),
                    "confidence": Number(0.7505422258637104),
                    "probabilities": Object {
                        "angry": Number(0.8752711129318552),
                        "calm": Number(0.12472888706814483)
                    },
                    "type": String("choice")
                }
            },

            "model": String("ggml-org/Laya-GGUF"),
            "usage": Object {
                "input_tokens": Number(111),
                "output_tokens": Number(0)
            }
        }
    )
    */

    pub async fn decode(response: Response) -> Result<Decision, ClientError> {
        response
            .json::<Decision>()
            .await
            .map_err(|e| ClientError::RequestError(e))
    }
}
