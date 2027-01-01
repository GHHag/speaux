mod answer;
mod client;
mod question;

pub use answer::{Answer, Decision, Model, ModelList, Usage};
pub use client::{Client, ClientError};
pub use question::{DecisionBasis, NoulCriteria, Question, ValidationError};

#[cfg(test)]
mod tests {
    use super::*;

    use std::{collections::HashMap, time::Duration};

    use serde_json::{Value, json};
    use tokio::runtime::Runtime;

    fn create_client() -> Client {
        let retry_policy = reqwest::retry::never();

        let mut headers = reqwest::header::HeaderMap::new();
        headers.append(reqwest::header::HOST, "world".parse().unwrap());

        let reqwest_client = reqwest::ClientBuilder::new()
            .timeout(Duration::new(10, 0))
            .retry(retry_policy)
            .default_headers(headers)
            .build()
            .unwrap();

        Client::new(
            "http://localhost:8080".to_string(),
            String::from("ggml-org/Laya-GGUF"),
            reqwest_client,
        )
        .unwrap()
    }

    fn build_decision_basis() -> DecisionBasis<'static> {
        let mut extra_body: HashMap<String, Option<Value>> = HashMap::new();
        extra_body.insert(String::from("test"), Some(vec!["abc", "def"].into()));

        let noul_criteria = Some(NoulCriteria {
            true_criteria: Some(json!("test")),
            false_criteria: Some(json!("test")),
        });

        DecisionBasis::new("I was charged twice. Please help.".into())
            .with_question(
                "billing".to_string(),
                Question::Noul {
                    instructions: Some("Is this about billing?".into()),
                    criteria: noul_criteria,
                },
            )
            .with_question(
                "tone".to_string(),
                Question::Choice {
                    instructions: Some("What is the tone?".into()),
                    criteria: HashMap::from([
                        ("calm".to_string(), None),
                        ("angry".to_string(), None),
                    ]),
                },
            )
            .with_question(
                "frustration".to_string(),
                Question::Score {
                    instructions: Some("How frustrated the customer appears".into()),
                    criteria: vec![
                        "Calm, just stating facts".into(),
                        "Frustrated but civil".into(),
                        "Very angry, strong language".into(),
                    ],
                },
            )
            .with_model("ggml-org/Laya-GGUF")
            .with_extra_body(extra_body)
    }

    fn create_decision_basis() -> DecisionBasis<'static> {
        let questions = HashMap::from([
            (
                "billing".to_string(),
                Question::Noul {
                    instructions: Some("Is this about billing?".into()),
                    criteria: None,
                },
            ),
            (
                "tone".to_string(),
                Question::Choice {
                    instructions: Some("What is the tone?".into()),
                    criteria: HashMap::from([
                        ("calm".to_string(), None),
                        ("angry".to_string(), None),
                    ]),
                },
            ),
            (
                "frustration".to_string(),
                Question::Score {
                    instructions: Some("How frustrated the customer appears".into()),
                    criteria: vec![
                        "Calm, just stating facts".into(),
                        "Frustrated but civil".into(),
                        "Very angry, strong language".into(),
                    ],
                },
            ),
        ]);

        let mut extra_body: HashMap<String, Option<Value>> = HashMap::new();
        extra_body.insert(String::from("test"), Some(vec!["abc", "def"].into()));

        DecisionBasis::new("I was charged twice. Please help.".into())
            .with_questions(questions)
            .with_extra_body(extra_body)
    }

    fn create_badly_formatted_decision_basis() -> DecisionBasis<'static> {
        let questions = HashMap::from([
            (
                "billing".to_string(),
                Question::Noul {
                    instructions: None,
                    criteria: None,
                },
            ),
            (
                "tone".to_string(),
                Question::Choice {
                    instructions: Some("What is the tone?".into()),
                    criteria: HashMap::from([
                        ("calm".to_string(), None),
                        ("angry".to_string(), None),
                    ]),
                },
            ),
        ]);
        DecisionBasis::new("I was charged twice. Please help.".into()).with_questions(questions)
    }

    #[test]
    fn test_client() {
        let client = create_client();

        #[cfg(feature = "zstd")]
        let client = client.with_zstd_compression();

        let decision_basis_1 = build_decision_basis();
        assert!(decision_basis_1.validate().is_ok());

        let decision_basis_2 = create_decision_basis();
        assert!(decision_basis_2.validate().is_ok());

        let decision_basis_3 = create_badly_formatted_decision_basis();
        assert!(decision_basis_3.validate().is_err());

        let rt = Runtime::new().unwrap();
        rt.block_on(async {
            let models = client.models().await.unwrap();
            println!("MODELS:\n{:?}", models);
            for model in models.models {
                println!(
                    "{:?}, {:?}, {:?}",
                    model.name, model.description, model.release_date
                );
            }

            let mut extra_headers = reqwest::header::HeaderMap::new();
            extra_headers.append(reqwest::header::AUTHORIZATION, "test".parse().unwrap());
            extra_headers.append(reqwest::header::HOST, "earth".parse().unwrap());

            let decision = client
                .make_decision(decision_basis_1, Some(extra_headers))
                .await
                .unwrap();
            println!("\n\nDECISION:\n{:?}", decision);

            let decision = client.make_decision(decision_basis_2, None).await.unwrap();
            println!("DECISION:\n{:?}", decision);

            for (question_type, answer) in &decision.answers {
                println!("\n\nQUESTION:\n{:?}\nANSWER:\n{:?}", question_type, answer);
            }
        });
    }
}
