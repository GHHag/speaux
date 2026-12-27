use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::client::ClientError;

#[derive(Debug, Clone, Serialize)]
pub struct NoulCriteria {
    true_criteria: Option<Value>,
    false_criteria: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Question {
    Noul {
        instructions: Option<Value>,
        criteria: Option<NoulCriteria>,
    },
    Choice {
        instructions: Option<Value>,
        criteria: HashMap<String, Option<Value>>,
    },
    Score {
        instructions: Option<Value>,
        criteria: Vec<Value>,
    },
}

#[derive(Debug, Serialize)]
pub struct DecisionBasis {
    state: Value,
    questions: HashMap<String, Question>,
    model: Option<String>,
    #[serde(flatten)]
    extra_body: Option<HashMap<String, Option<Value>>>,
}

impl DecisionBasis {
    pub fn new(state: Value) -> Self {
        Self {
            state: state,
            questions: HashMap::new(),
            model: None,
            extra_body: None,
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
            extra_body: None,
        }
    }

    pub fn with_model(mut self, model: String) -> Self {
        self.model = Some(model);

        self
    }

    pub fn with_extra_body(mut self, extra_body: HashMap<String, Option<Value>>) -> Self {
        self.extra_body = Some(extra_body);

        self
    }

    pub fn resolve_model(&mut self, model: &'static str) {
        if self.model.is_none() {
            self.model = Some(model.to_string());
        }
    }

    pub fn validate_decision_basis(&self) -> Result<(), ClientError> {
        if self.questions.is_empty() {
            return Err(ClientError::Decision(String::from(
                "At least one question is required.",
            )));
        }

        for (name, question) in &self.questions {
            if let Question::Score {
                instructions: _instructions,
                criteria: criteria,
            } = question
                && criteria.is_empty()
            {
                return Err(ClientError::Decision(format!(
                    "Score question '{}' has no criteria. At least one score is required.",
                    name,
                )));
            }
        }

        Ok(())
    }
}
