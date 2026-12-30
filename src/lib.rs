mod answer;
mod client;
mod question;

pub use answer::{Answer, Decision, Usage};
pub use client::{Client, ClientError};
pub use question::{DecisionBasis, NoulCriteria, Question, ValidationError};

/*
State

Your data (the state) - text, JSON/object, or images

TypeSafe primitives (questions)

State can be a simple string or a structured JSON value
The simplest state is a plain string:
state = "My card was charged twice."

State can also be a JSON object or array containing related context, examples, and other information that helps the model answer the associated questions. Think of state as the material you would present to a panel of experts before asking them to make a judgment. In Python, pass the corresponding string, dictionary, or list directly to client.system_one(state=...).

Format	Useful for	                                            Example
String	A message, article, or passage	                        "My card was charged twice."
Object	Named fields, related records, or application state	    {"message": "My card was charged twice.", "order_id": "A-104"}
Array	A sequence of messages or records	                    ["Hi", "My customer number is TS1337.", "My card was charged twice."]

Use an object for most requests so each part of the state has a descriptive name and its relationships remain clear. A string is suitable when the use case is simple and requires only one piece of text.

The following object is one state, even though it contains a conversation, an order, and a policy. Put related information together when the decision requires comparing those parts.
{
  "ticket": {
    "subject": "Duplicate charge",
    "messages": [
      {"from": "customer", "text": "I was charged twice for order A-104. Please refund the duplicate."},
      {"from": "support", "text": "We are checking the charges."}
    ]
  },
  "order": {
    "id": "A-104",
    "charges": [
      {"amount_usd": 49, "status": "captured"},
      {"amount_usd": 49, "status": "captured"}
    ]
  },
  "refund_policy": "Duplicate charges are eligible for a refund."
}
*/

/*
Primitives (Questions)

Type	What it answers	            Returns
Choice	Which of these options?	    choice, probabilities, confidence
Score	Which level?	            score, legend, probabilities, confidence
Noul	Is this true?	            noul (0 to 1)
Box	    Where is it in this image?	box (top, bottom, left, right), confidence

Question type	Goal	                        Returns
Choice	        Choose an option from a list	choice, probabilities, confidence
Score	        Score the state on a rubric	    score, probabilities, confidence
Noul	        Is this statement true?	        noul (0–1)
Box	            Where is it in this image?	    box (top, bottom, left, right), confidence

Any mix of question types can go in a single request. Every question is evaluated in parallel and in isolation against the same state in one go. Adding questions barely changes the response time. Each question is evaluated independently, so adding more questions does not create context-rot.

You can ask one question or send several together. Every question in a request sees the same state, is evaluated independently, and returns a typed answer under the ID you chose.
Every question has an ID, a type, and instructions. Choice and Score questions also take criteria, which define the options for a Choice question or the levels for a Score. Noul questions accept criteria as an optional clarification of what yes and no mean.
- ID. The key you pick, such as refund_requested. It identifies the answer in the response.
- type. One of choice, score, noul, or box.
- instructions. The question you are asking about the state. This is where your evaluation logic goes. Write it as a clear, specific question, or as a statement for the model to judge. A string is enough for most questions. It can also be an object or an array, which puts the question in one field and the data it refers to in others; see Use structure in the questions.
- criteria. The possible answers: a map of options for a Choice question, an ordered list of levels for a Score, and an optional description of yes and no for a Noul. Each question type’s page covers its shape.

If two types both seem to fit, prefer the one whose answer your code can act on directly. A Choice between refund, rebook, and information maps straight onto three code paths. A Score of customer frustration maps onto a threshold. A Noul maps onto an if.
*/

/*
Answers

Answers are primitives too. Each question type returns a typed value that your code can compare, threshold, sort, pass into further logic, or put into the state of a follow-up request (see When one question depends on another).

Type	Answer fields	                            How to read it
Choice	choice, probabilities, confidence	        choice is the selected option. probabilities is the distribution across every option. confidence summarizes how peaked that distribution is.
Score	score, legend, probabilities, confidence	score is a position along your levels, and can fall between two of them. legend repeats the levels by number. probabilities is the distribution across levels.
Noul	noul	                                    The probability that the answer is yes. Near 1 is a strong yes, near 0 a strong no, near 0.5 uncertain. Noul has no separate confidence.
Box	    box, confidence	                            box holds the four edges, top, bottom, left, and right, each a fraction of the image’s width or height from 0 to 1. A Box always returns a location, so pair it with a Noul question that asks whether the target is in the image at all.

Two properties of these answers make them composable:
- Every answer is constrained to the options you supplied. The model returns a probability distribution over your options or levels, never a value outside them. Your code never has to recover a value from generated prose.
- Every answer is independent. One question’s answer is not hidden context for another. You can add or remove questions without changing the others’ results.

Some question types also return confidence; each type’s page says whether its answers include it. Confidence explains how to use an answer’s probabilities to decide when to act automatically and when to escalate to a person. It also covers when confidence is the better check.
*/

/*
Reuse clients
Make sure to reuse a client instance when sending multiple requests. Setting up a new client involves the overhead of starting new connections and TLS handshakes.

Ensure zstd is available
The clients compress request bodies of 1 KiB or more with zstd, which reduces upload size and time, especially for large states.
Compression can be configured or disabled via the compression client constructor argument.

Create a client per thread
TypeSafeClient can be shared between threads, but under heavy load its connection pool becomes the bottleneck. Create one client per thread and reuse it for every request that thread sends.

HTTP/2
The clients use HTTP/1.1 by default and can switch to HTTP/2:
    - HTTP/1.1 sends one request at a time per connection and opens a connection for each concurrent request, up to the connection limit. Concurrency scales with the number of connections, at the cost of a TLS handshake for each new one.
    - HTTP/2 multiplexes every request from one client over a single connection. It needs only one handshake and one socket, but that connection caps the client’s throughput.
Keep the default HTTP/1.1 for high request rates. Use HTTP/2 for low to moderate concurrency when you want fewer connections, for example behind a proxy or firewall that limits them.
*/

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
            "test".to_string(),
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
        ]);
        DecisionBasis::new("I was charged twice. Please help.".into()).with_questions(questions)
    }

    #[test]
    fn test_client() {
        let client = create_client();

        let decision_basis_1 = build_decision_basis();
        decision_basis_1.validate().unwrap();
        let decision_basis_2 = create_decision_basis();
        decision_basis_2.validate().unwrap();
        let decision_basis_3 = create_badly_formatted_decision_basis();
        decision_basis_3.validate().unwrap();

        let rt = Runtime::new().unwrap();
        rt.block_on(async {
            let models = client.models().await.unwrap();
            println!("MODELS:\n{:?}", models.text().await);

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

            let decision = client.make_decision(decision_basis_3, None).await.unwrap();
            println!("DECISION:\n{:?}", decision);
        });
    }
}
