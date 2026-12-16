//! Provider-neutral instructor interface.
//!
//! Lesson and persistence logic depend only on these types. A provider
//! adapter (the scripted demo today, a secured-gateway client later) turns an
//! [`InstructorRequest`] into an [`InstructorResponse`]. No provider-specific
//! request or response format leaks past this module.

use crate::model::{GatingOutcome, InstructorMode, ScopeCategory, TurnRole};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Number of recent turns sent for continuity. The full history stays local.
pub const RECENT_TURN_LIMIT: usize = 8;

/// Maximum accepted length of instructor feedback, in characters.
pub const MAX_FEEDBACK_CHARS: usize = 12_000;

/// One prior turn included in the context packet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextTurn {
    pub role: TurnRole,
    pub content: String,
}

/// The minimal context sent with a request: lesson identity, the guided
/// practice scenario, and recent turns. No profile data or local database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructorContext {
    pub course_id: String,
    pub lesson_id: String,
    pub lesson_version: String,
    pub guided_practice: String,
    pub recent_turns: Vec<ContextTurn>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructorRequest {
    pub context: InstructorContext,
    pub student_message: String,
    /// The local (non-authoritative) scope classification.
    pub local_scope: ScopeCategory,
}

/// Structured learning evidence returned alongside learner-facing prose.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackDetail {
    pub accurate: Vec<String>,
    pub to_refine: Vec<String>,
    pub follow_up_question: Option<String>,
    pub flagged_for_review: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstructorResponse {
    /// Learner-facing feedback text.
    pub feedback: String,
    pub detail: FeedbackDetail,
    pub mode: InstructorMode,
    pub provider: String,
    pub model: Option<String>,
    /// The provider's own scope assessment of the student message.
    pub scope_assessment: ScopeCategory,
    pub gating_outcome: GatingOutcome,
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum ProviderError {
    #[error("instructor service unavailable: {0}")]
    Unavailable(String),
    #[error("instructor request timed out")]
    Timeout,
    #[error("instructor returned an invalid response: {0}")]
    InvalidResponse(String),
}

/// A source of instructor feedback.
pub trait InstructorProvider: Send + Sync {
    fn mode(&self) -> InstructorMode;
    fn respond(&self, request: &InstructorRequest) -> Result<InstructorResponse, ProviderError>;
}

/// Rejects responses that must not be shown or saved as feedback.
pub fn validate_response(response: &InstructorResponse) -> Result<(), ProviderError> {
    let text = response.feedback.trim();
    if text.is_empty() {
        return Err(ProviderError::InvalidResponse("empty feedback".into()));
    }
    if text.chars().count() > MAX_FEEDBACK_CHARS {
        return Err(ProviderError::InvalidResponse("feedback too long".into()));
    }
    if response.provider.trim().is_empty() {
        return Err(ProviderError::InvalidResponse(
            "missing provider metadata".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(feedback: &str) -> InstructorResponse {
        InstructorResponse {
            feedback: feedback.into(),
            detail: FeedbackDetail::default(),
            mode: InstructorMode::Demo,
            provider: "demo".into(),
            model: None,
            scope_assessment: ScopeCategory::InScope,
            gating_outcome: GatingOutcome::Answered,
        }
    }

    #[test]
    fn rejects_empty_or_oversized_feedback() {
        assert!(validate_response(&response("  ")).is_err());
        assert!(validate_response(&response(&"x".repeat(MAX_FEEDBACK_CHARS + 1))).is_err());
        assert!(validate_response(&response("Specific feedback.")).is_ok());
    }
}
