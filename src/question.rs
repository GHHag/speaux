use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone, Default, Serialize)]
pub struct NoulCriteria {
    #[serde(rename = "true", skip_serializing_if = "Option::is_none")]
    pub true_criteria: Option<Value>,
    #[serde(rename = "false", skip_serializing_if = "Option::is_none")]
    pub false_criteria: Option<Value>,
}

impl NoulCriteria {
    fn has_description(&self) -> bool {
        is_described(&self.true_criteria) || is_described(&self.false_criteria)
    }
}

fn is_described(value: &Option<Value>) -> bool {
    value.as_ref().is_some_and(|value| !value.is_null())
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Question {
    Noul {
        #[serde(skip_serializing_if = "Option::is_none")]
        instructions: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<NoulCriteria>,
    },
    Choice {
        #[serde(skip_serializing_if = "Option::is_none")]
        instructions: Option<Value>,
        criteria: HashMap<String, Option<Value>>,
    },
    Score {
        #[serde(skip_serializing_if = "Option::is_none")]
        instructions: Option<Value>,
        criteria: Vec<Value>,
    },
}

#[derive(Debug, Serialize)]
pub struct DecisionBasis<'a> {
    state: Value,
    questions: HashMap<String, Question>,
    pub(crate) model: Option<&'a str>,
    #[serde(flatten)]
    extra_body: Option<HashMap<String, Option<Value>>>,
}

impl<'a> DecisionBasis<'a> {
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

    pub fn with_questions(mut self, questions: HashMap<String, Question>) -> Self {
        self.questions = questions;

        self
    }

    pub fn with_model(mut self, model: &'a str) -> Self {
        self.model = Some(model);

        self
    }

    pub fn with_extra_body(mut self, extra_body: HashMap<String, Option<Value>>) -> Self {
        self.extra_body = Some(extra_body);

        self
    }

    pub(crate) fn validate(&self) -> Result<(), ValidationError> {
        if self.questions.is_empty() {
            return Err(ValidationError::NoQuestions);
        }

        for (name, question) in &self.questions {
            match question {
                Question::Score { criteria, .. } if criteria.is_empty() => {
                    return Err(ValidationError::EmptyScoreCriteria { name: name.clone() });
                }
                Question::Choice { criteria, .. } if criteria.is_empty() => {
                    return Err(ValidationError::EmptyChoiceCriteria { name: name.clone() });
                }
                Question::Noul {
                    instructions,
                    criteria,
                } if !is_described(instructions)
                    && !criteria.as_ref().is_some_and(NoulCriteria::has_description) =>
                {
                    return Err(ValidationError::UndescribedNoul { name: name.clone() });
                }
                _ => {}
            }
        }

        Ok(())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("At least one question is required.")]
    NoQuestions,

    #[error("Score question '{name}' has no criteria. At least one score is required.")]
    EmptyScoreCriteria { name: String },

    #[error("Choice question '{name}' has no criteria. At least one choice is required.")]
    EmptyChoiceCriteria { name: String },

    #[error("Noul question '{name}' needs instructions or at least one described outcome.")]
    UndescribedNoul { name: String },
}
