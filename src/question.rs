use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize)]
pub struct NoulCriteria {
    true_criteria: Option<Value>,
    false_criteria: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Question {
    Noul {
        instructions: Value,
        criteria: Option<NoulCriteria>,
    },
    Choice {
        instructions: Value,
        criteria: HashMap<String, Option<Value>>,
    },
    Score {
        instructions: Value,
        criteria: Vec<Value>,
    },
}

#[derive(Debug, Serialize)]
pub struct DecisionBasis {
    state: Value,
    questions: HashMap<String, Question>,
    model: Option<String>,
    // retry: Option<RetryPolicy>,
    // timeout: Option<f32>,
    // extra_headers: Option<HashMap<String, String>>,
    // extra_body: Option<HashMap<String, Option<Value>>>,
}

impl DecisionBasis {
    pub fn new(state: Value) -> Self {
        Self {
            state: state,
            questions: HashMap::new(),
            model: None,
        }
    }

    pub fn with_question(mut self, question_key: String, question: Question) -> Self {
        self.questions.insert(question_key, question);

        self
    }

    pub fn with_questions(state: Value, questions: HashMap<String, Question>) -> Self {
        Self {
            state: state,
            questions: questions,
            model: None,
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = Some(model);

        self
    }

    // pub fn with_retry_policy(mut self, retry_policy: RetryPolicy) -> Self {
    //     self.retry = Some(retry_policy);
    //
    //     self
    // }

    // pub fn with_timeout(mut self, timeout: f32) -> Self {
    //     self.timeout = Some(timeout);
    //
    //     self
    // }

    // pub fn with_extra_headers(mut self, extra_headers: HashMap<String, String>) -> Self {
    //     self.extra_headers = extra_headers;
    //
    //     self
    // }

    // pub fn with_extra_body(mut self, extra_body: HashMap<String, Option<Value>>) -> Self {
    //     self.extra_body = extra_body;
    //
    //     self
    // }

    fn normalize_decision_basis(self) -> HashMap<String, Question> {
        self.questions
    }

    fn _validate_score_criteria(&self) -> Result<(), &'static str> {
        Ok(())
    }
}
