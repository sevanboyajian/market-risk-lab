//! Core data types shared by the store, the instructor layer, and the desktop shell.
//!
//! Enum values are stored in SQLite as stable lowercase strings. Do not rename
//! an existing string value without a migration.

use serde::{Deserialize, Serialize};

/// Declares a string-backed enum with `as_str` and `parse` helpers.
macro_rules! str_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($variant),+ }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value { $($text => Some(Self::$variant),)+ _ => None }
            }
        }
    };
}

str_enum!(
    /// Who wrote a conversation turn.
    TurnRole { Student => "student", Instructor => "instructor" }
);

str_enum!(
    /// Delivery/evaluation status of a turn.
    ///
    /// Student turns move `pending` -> `evaluated`, or `pending` -> `failed`
    /// -> `pending` (retry) -> `evaluated`. Instructor turns are `delivered`.
    TurnStatus {
        Pending => "pending",
        Failed => "failed",
        Evaluated => "evaluated",
        Delivered => "delivered",
    }
);

str_enum!(
    /// Whether an instructor response came from a real model or the scripted demo.
    InstructorMode { Demo => "demo", Live => "live" }
);

str_enum!(
    /// Scope classification of a student message (architecture §5A).
    ScopeCategory {
        InScope => "in_scope",
        Adjacent => "adjacent",
        OffTopic => "off_topic",
        Prohibited => "prohibited",
    }
);

str_enum!(
    /// What the gating layer did with a student message.
    GatingOutcome {
        Answered => "answered",
        Redirected => "redirected",
        Declined => "declined",
        Blocked => "blocked",
    }
);

/// A persistent lesson conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub profile_id: String,
    pub course_id: String,
    pub course_version: String,
    pub lesson_id: String,
    pub lesson_version: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

/// One student or instructor message within a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Turn {
    pub id: String,
    pub session_id: String,
    /// Monotonic order within the session, starting at 1.
    pub seq: i64,
    pub role: TurnRole,
    pub content: String,
    pub status: TurnStatus,
    /// For instructor turns: the student turn this feedback addresses.
    pub responds_to_turn_id: Option<String>,
    pub instructor_mode: Option<InstructorMode>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub scope_category: Option<ScopeCategory>,
    pub gating_outcome: Option<GatingOutcome>,
    pub failure_reason: Option<String>,
    /// Number of instructor requests attempted for a student turn.
    pub attempt_count: i64,
    /// Structured learning evidence, stored separately from learner-facing prose.
    pub feedback_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Current UTC timestamp in RFC 3339 format with millisecond precision.
pub fn now_utc() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// A new random UUID (v4) as a lowercase hyphenated string.
pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_strings_round_trip() {
        for s in [
            ScopeCategory::InScope,
            ScopeCategory::Adjacent,
            ScopeCategory::OffTopic,
            ScopeCategory::Prohibited,
        ] {
            assert_eq!(ScopeCategory::parse(s.as_str()), Some(s));
        }
        for s in [
            TurnStatus::Pending,
            TurnStatus::Failed,
            TurnStatus::Evaluated,
            TurnStatus::Delivered,
        ] {
            assert_eq!(TurnStatus::parse(s.as_str()), Some(s));
        }
        assert_eq!(TurnRole::parse("nobody"), None);
    }

    #[test]
    fn serde_uses_snake_case_strings() {
        assert_eq!(
            serde_json::to_string(&ScopeCategory::OffTopic).unwrap(),
            "\"off_topic\""
        );
        assert_eq!(
            serde_json::to_string(&InstructorMode::Demo).unwrap(),
            "\"demo\""
        );
    }
}
