//! The lesson conversation workflow used by the desktop shell.
//!
//! Ordering guarantees (prototype spec §5):
//! 1. A student message is saved as `pending` before any instructor request.
//! 2. Instructor feedback is saved, and the student turn marked `evaluated`,
//!    in one transaction before the turn is reported complete.
//! 3. A failed request leaves the message saved as `failed` and retryable.
//!    Retrying reuses the same turn, so it is never duplicated.

use crate::gating::{self, EscalationLevel, MisuseThresholds};
use crate::instructor::{
    validate_response, ContextTurn, InstructorContext, InstructorProvider, InstructorRequest,
    RECENT_TURN_LIMIT,
};
use crate::lesson::Lesson;
use crate::model::{InstructorMode, Session, Turn, TurnRole, TurnStatus};
use crate::store::{Store, StoreError};
use serde::Serialize;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, RwLock};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("{0}")]
    Input(String),
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("feedback for this message is already being requested")]
    Busy,
    /// The instructor request failed; `turn` is the saved, retryable message.
    #[error("instructor unavailable: {message}")]
    Provider { message: String, turn: Box<Turn> },
    #[error("internal lock poisoned")]
    Poisoned,
}

/// A restored or new lesson conversation.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub session: Session,
    pub turns: Vec<Turn>,
    /// True when an existing session was restored rather than created.
    pub resumed: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackResult {
    pub student_turn: Turn,
    pub instructor_turn: Turn,
    pub escalation: EscalationLevel,
}

pub struct LessonService {
    store: Mutex<Store>,
    /// Swappable so the learner can move between Demo and Live modes.
    provider: RwLock<Arc<dyn InstructorProvider>>,
    lesson: Lesson,
    course_version: String,
    thresholds: MisuseThresholds,
    in_flight: Mutex<HashSet<String>>,
}

/// Removes a turn from the in-flight set when the request ends, however it ends.
struct InFlightGuard<'a> {
    set: &'a Mutex<HashSet<String>>,
    id: String,
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        if let Ok(mut set) = self.set.lock() {
            set.remove(&self.id);
        }
    }
}

impl LessonService {
    /// Creates the service and recovers any requests interrupted by an
    /// unclean shutdown. Call once at application start.
    pub fn new(
        mut store: Store,
        provider: Arc<dyn InstructorProvider>,
        lesson: Lesson,
        course_version: impl Into<String>,
        thresholds: MisuseThresholds,
    ) -> Result<Self, ServiceError> {
        store.recover_interrupted()?;
        Ok(Self {
            store: Mutex::new(store),
            provider: RwLock::new(provider),
            lesson,
            course_version: course_version.into(),
            thresholds,
            in_flight: Mutex::new(HashSet::new()),
        })
    }

    pub fn lesson(&self) -> &Lesson {
        &self.lesson
    }

    pub fn instructor_mode(&self) -> InstructorMode {
        self.current_provider()
            .map(|p| p.mode())
            .unwrap_or(InstructorMode::Demo)
    }

    fn current_provider(&self) -> Result<Arc<dyn InstructorProvider>, ServiceError> {
        self.provider
            .read()
            .map(|p| Arc::clone(&p))
            .map_err(|_| ServiceError::Poisoned)
    }

    /// Replaces the instructor provider for subsequent requests. A request
    /// already in flight finishes with the provider it started with.
    pub fn set_provider(&self, provider: Arc<dyn InstructorProvider>) -> Result<(), ServiceError> {
        *self.provider.write().map_err(|_| ServiceError::Poisoned)? = provider;
        Ok(())
    }

    /// Reads a non-secret application setting.
    pub fn setting(&self, key: &str) -> Result<Option<String>, ServiceError> {
        Ok(self.store()?.get_setting(key)?)
    }

    /// Writes (or with `None`, deletes) a non-secret application setting.
    pub fn set_setting(&self, key: &str, value: Option<&str>) -> Result<(), ServiceError> {
        let mut store = self.store()?;
        match value {
            Some(v) => store.set_setting(key, v)?,
            None => store.delete_setting(key)?,
        }
        Ok(())
    }

    fn store(&self) -> Result<MutexGuard<'_, Store>, ServiceError> {
        self.store.lock().map_err(|_| ServiceError::Poisoned)
    }

    /// Restores the most recent active session for this lesson, or creates one.
    pub fn open_session(&self) -> Result<SessionView, ServiceError> {
        let mut store = self.store()?;
        let profile = store.get_or_create_profile()?;
        let meta = &self.lesson.meta;
        let (session, resumed) =
            match store.find_resumable_session(&profile, &meta.course_id, &meta.lesson_id)? {
                Some(session) => (session, true),
                None => (
                    store.create_session(
                        &profile,
                        &meta.course_id,
                        &self.course_version,
                        &meta.lesson_id,
                        &meta.lesson_version,
                    )?,
                    false,
                ),
            };
        let turns = store.list_turns(&session.id)?;
        Ok(SessionView {
            session,
            turns,
            resumed,
        })
    }

    /// Validates, classifies, and saves a student message as `pending`.
    pub fn submit(&self, session_id: &str, text: &str) -> Result<Turn, ServiceError> {
        let content =
            gating::validate_input(text).map_err(|e| ServiceError::Input(e.to_string()))?;
        let scope = gating::classify(&content);
        let mut store = self.store()?;
        // Ensure the session exists before saving.
        store.get_session(session_id)?;
        Ok(store.insert_student_turn(session_id, &content, scope)?)
    }

    /// Requests instructor feedback for a saved student turn (first attempt or
    /// retry). The database lock is not held while waiting on the provider.
    pub fn request_feedback(&self, student_turn_id: &str) -> Result<FeedbackResult, ServiceError> {
        {
            let mut set = self.in_flight.lock().map_err(|_| ServiceError::Poisoned)?;
            if !set.insert(student_turn_id.to_string()) {
                return Err(ServiceError::Busy);
            }
        }
        let _guard = InFlightGuard {
            set: &self.in_flight,
            id: student_turn_id.to_string(),
        };

        let (student, request) = {
            let mut store = self.store()?;
            let student = store.begin_attempt(student_turn_id)?;
            let session = store.get_session(&student.session_id)?;
            let history = store.list_turns(&session.id)?;
            let request = self.build_request(&session, &history, &student);
            (student, request)
        };

        let provider = self.current_provider()?;
        let outcome = provider
            .respond(&request)
            .and_then(|response| validate_response(&response).map(|_| response));

        let mut store = self.store()?;
        match outcome {
            Ok(response) => {
                let (student_turn, instructor_turn) =
                    store.record_instructor_response(&student.id, &response)?;
                let escalation = self.escalation(&store, &student.session_id)?;
                Ok(FeedbackResult {
                    student_turn,
                    instructor_turn,
                    escalation,
                })
            }
            Err(err) => {
                let message = err.to_string();
                let turn = store.record_failure(&student.id, &message)?;
                Err(ServiceError::Provider {
                    message,
                    turn: Box::new(turn),
                })
            }
        }
    }

    fn build_request(
        &self,
        session: &Session,
        history: &[Turn],
        student: &Turn,
    ) -> InstructorRequest {
        let completed: Vec<&Turn> = history
            .iter()
            .filter(|t| t.id != student.id)
            .filter(|t| matches!(t.status, TurnStatus::Evaluated | TurnStatus::Delivered))
            .collect();
        let start = completed.len().saturating_sub(RECENT_TURN_LIMIT);
        let recent_turns = completed[start..]
            .iter()
            .map(|t| ContextTurn {
                role: t.role,
                content: t.content.clone(),
            })
            .collect();
        InstructorRequest {
            context: InstructorContext {
                course_id: session.course_id.clone(),
                lesson_id: session.lesson_id.clone(),
                lesson_version: session.lesson_version.clone(),
                guided_practice: self.lesson.guided_practice().unwrap_or_default(),
                recent_turns,
            },
            student_message: student.content.clone(),
            local_scope: student
                .scope_category
                .unwrap_or(crate::model::ScopeCategory::InScope),
        }
    }

    fn escalation(&self, store: &Store, session_id: &str) -> Result<EscalationLevel, ServiceError> {
        let session = store.get_session(session_id)?;
        let since = match self.thresholds.window_hours {
            Some(hours) => (chrono::Utc::now() - chrono::Duration::hours(i64::from(hours)))
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            None => String::new(),
        };
        let counts = store.misuse_counts(&session.profile_id, &since)?;
        Ok(gating::evaluate_escalation(counts, self.thresholds))
    }
}

/// Convenience for callers that need to know whether a turn needs a retry.
pub fn awaiting_feedback(turn: &Turn) -> bool {
    turn.role == TurnRole::Student
        && matches!(turn.status, TurnStatus::Pending | TurnStatus::Failed)
}
