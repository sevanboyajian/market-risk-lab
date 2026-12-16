//! SQLite persistence: versioned migrations, sessions, and ordered turns.
//!
//! All multi-row changes run inside a transaction. Timestamps are UTC
//! RFC 3339 strings and identifiers are UUID v4 strings.

use crate::gating::MisuseCounts;
use crate::instructor::InstructorResponse;
use crate::model::{
    new_id, now_utc, GatingOutcome, InstructorMode, ScopeCategory, Session, Turn, TurnRole,
    TurnStatus,
};
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use std::path::Path;
use thiserror::Error;

/// Ordered list of schema migrations. Append only; never edit an applied one.
const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("../migrations/0001_initial.sql")),
    (2, include_str!("../migrations/0002_app_settings.sql")),
];

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("record not found: {0}")]
    NotFound(String),
    #[error("invalid state: {0}")]
    InvalidState(String),
    #[error("stored value is not recognized: {0}")]
    Corrupt(String),
}

pub type StoreResult<T> = Result<T, StoreError>;

pub struct Store {
    conn: Connection,
}

impl Store {
    /// Opens (or creates) the database file and applies pending migrations.
    pub fn open(path: &Path) -> StoreResult<Self> {
        let conn = Connection::open(path)?;
        // Rollback journal (not WAL): a single-user desktop app gains nothing
        // from WAL, and Tauri may exit without dropping the connection, which
        // would leave -wal/-shm files behind. FULL sync favours durability.
        conn.pragma_update(None, "journal_mode", "DELETE")?;
        conn.pragma_update(None, "synchronous", "FULL")?;
        Self::init(conn)
    }

    /// An in-memory database for tests.
    pub fn open_in_memory() -> StoreResult<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> StoreResult<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        let mut store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&mut self) -> StoreResult<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );",
        )?;
        for (version, sql) in MIGRATIONS {
            let tx = self.conn.transaction()?;
            let applied: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
                [version],
                |r| r.get(0),
            )?;
            if !applied {
                tx.execute_batch(sql)?;
                tx.execute(
                    "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                    params![version, now_utc()],
                )?;
            }
            tx.commit()?;
        }
        Ok(())
    }

    /// Reads a non-secret application setting.
    pub fn get_setting(&self, key: &str) -> StoreResult<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT value FROM app_settings WHERE key = ?1",
                [key],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Writes a non-secret application setting. Never pass a secret here.
    pub fn set_setting(&mut self, key: &str, value: &str) -> StoreResult<()> {
        self.conn.execute(
            "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now_utc()],
        )?;
        Ok(())
    }

    pub fn delete_setting(&mut self, key: &str) -> StoreResult<()> {
        self.conn
            .execute("DELETE FROM app_settings WHERE key = ?1", [key])?;
        Ok(())
    }

    /// Highest applied migration version.
    pub fn schema_version(&self) -> StoreResult<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )?)
    }

    /// Returns the single local profile, creating it on first use. The profile
    /// is a random identifier only; no real-world identity is stored.
    pub fn get_or_create_profile(&mut self) -> StoreResult<String> {
        let tx = self.conn.transaction()?;
        let existing: Option<String> = tx
            .query_row(
                "SELECT id FROM local_profile ORDER BY created_at LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let id = match existing {
            Some(id) => id,
            None => {
                let id = new_id();
                tx.execute(
                    "INSERT INTO local_profile (id, created_at) VALUES (?1, ?2)",
                    params![id, now_utc()],
                )?;
                id
            }
        };
        tx.commit()?;
        Ok(id)
    }

    /// The most recently updated active session for a lesson, if any.
    pub fn find_resumable_session(
        &self,
        profile_id: &str,
        course_id: &str,
        lesson_id: &str,
    ) -> StoreResult<Option<Session>> {
        Ok(self
            .conn
            .query_row(
                &format!(
                    "SELECT {SESSION_COLUMNS} FROM conversation_sessions
                     WHERE profile_id = ?1 AND course_id = ?2 AND lesson_id = ?3 AND status = 'active'
                     ORDER BY updated_at DESC LIMIT 1"
                ),
                params![profile_id, course_id, lesson_id],
                session_from_row,
            )
            .optional()?)
    }

    pub fn create_session(
        &mut self,
        profile_id: &str,
        course_id: &str,
        course_version: &str,
        lesson_id: &str,
        lesson_version: &str,
    ) -> StoreResult<Session> {
        let now = now_utc();
        let session = Session {
            id: new_id(),
            profile_id: profile_id.into(),
            course_id: course_id.into(),
            course_version: course_version.into(),
            lesson_id: lesson_id.into(),
            lesson_version: lesson_version.into(),
            status: "active".into(),
            created_at: now.clone(),
            updated_at: now,
        };
        self.conn.execute(
            "INSERT INTO conversation_sessions
             (id, profile_id, course_id, course_version, lesson_id, lesson_version, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                session.id,
                session.profile_id,
                session.course_id,
                session.course_version,
                session.lesson_id,
                session.lesson_version,
                session.status,
                session.created_at,
                session.updated_at
            ],
        )?;
        Ok(session)
    }

    pub fn get_session(&self, session_id: &str) -> StoreResult<Session> {
        self.conn
            .query_row(
                &format!("SELECT {SESSION_COLUMNS} FROM conversation_sessions WHERE id = ?1"),
                [session_id],
                session_from_row,
            )
            .optional()?
            .ok_or_else(|| StoreError::NotFound(format!("session {session_id}")))
    }

    /// All turns of a session in their original order.
    pub fn list_turns(&self, session_id: &str) -> StoreResult<Vec<Turn>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {TURN_COLUMNS} FROM conversation_turns WHERE session_id = ?1 ORDER BY seq"
        ))?;
        let rows = stmt.query_map([session_id], raw_turn_from_row)?;
        rows.map(|r| r.map_err(StoreError::from).and_then(RawTurn::into_turn))
            .collect()
    }

    pub fn get_turn(&self, turn_id: &str) -> StoreResult<Turn> {
        get_turn_in(&self.conn, turn_id)
    }

    /// Saves a student message as `pending`. Fails if the session already has
    /// a student turn waiting for feedback, so turns cannot be reordered or
    /// skipped past an unanswered message.
    pub fn insert_student_turn(
        &mut self,
        session_id: &str,
        content: &str,
        scope: ScopeCategory,
    ) -> StoreResult<Turn> {
        let tx = self.conn.transaction()?;
        let unresolved: i64 = tx.query_row(
            "SELECT COUNT(*) FROM conversation_turns
             WHERE session_id = ?1 AND role = 'student' AND status IN ('pending', 'failed')",
            [session_id],
            |r| r.get(0),
        )?;
        if unresolved > 0 {
            return Err(StoreError::InvalidState(
                "a previous message is still waiting for instructor feedback".into(),
            ));
        }
        let id = new_id();
        let now = now_utc();
        let seq = next_seq(&tx, session_id)?;
        tx.execute(
            "INSERT INTO conversation_turns
             (id, session_id, seq, role, content, status, scope_category, attempt_count, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'student', ?4, 'pending', ?5, 0, ?6, ?6)",
            params![id, session_id, seq, content, scope.as_str(), now],
        )?;
        touch_session(&tx, session_id, &now)?;
        let turn = get_turn_in(&tx, &id)?;
        tx.commit()?;
        Ok(turn)
    }

    /// Moves a pending or failed student turn to `pending` for a (re)try and
    /// counts the attempt. Returns the updated turn.
    pub fn begin_attempt(&mut self, turn_id: &str) -> StoreResult<Turn> {
        let tx = self.conn.transaction()?;
        let turn = get_turn_in(&tx, turn_id)?;
        require_awaiting_feedback(&turn)?;
        tx.execute(
            "UPDATE conversation_turns
             SET status = 'pending', failure_reason = NULL, attempt_count = attempt_count + 1, updated_at = ?2
             WHERE id = ?1",
            params![turn_id, now_utc()],
        )?;
        let turn = get_turn_in(&tx, turn_id)?;
        tx.commit()?;
        Ok(turn)
    }

    /// Marks a student turn as failed and retryable. The message is kept.
    pub fn record_failure(&mut self, turn_id: &str, reason: &str) -> StoreResult<Turn> {
        let tx = self.conn.transaction()?;
        let turn = get_turn_in(&tx, turn_id)?;
        require_awaiting_feedback(&turn)?;
        tx.execute(
            "UPDATE conversation_turns SET status = 'failed', failure_reason = ?2, updated_at = ?3 WHERE id = ?1",
            params![turn_id, reason, now_utc()],
        )?;
        let turn = get_turn_in(&tx, turn_id)?;
        tx.commit()?;
        Ok(turn)
    }

    /// Saves instructor feedback and marks the student turn evaluated, in one
    /// transaction. Returns `(student_turn, instructor_turn)`.
    pub fn record_instructor_response(
        &mut self,
        student_turn_id: &str,
        response: &InstructorResponse,
    ) -> StoreResult<(Turn, Turn)> {
        let tx = self.conn.transaction()?;
        let student = get_turn_in(&tx, student_turn_id)?;
        require_awaiting_feedback(&student)?;
        let id = new_id();
        let now = now_utc();
        let seq = next_seq(&tx, &student.session_id)?;
        let detail_json = serde_json::to_string(&response.detail)
            .map_err(|e| StoreError::InvalidState(format!("cannot encode feedback detail: {e}")))?;
        tx.execute(
            "INSERT INTO conversation_turns
             (id, session_id, seq, role, content, status, responds_to_turn_id, instructor_mode,
              provider, model, scope_category, gating_outcome, attempt_count, feedback_json, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'instructor', ?4, 'delivered', ?5, ?6, ?7, ?8, ?9, ?10, 0, ?11, ?12, ?12)",
            params![
                id,
                student.session_id,
                seq,
                response.feedback,
                student.id,
                response.mode.as_str(),
                response.provider,
                response.model,
                response.scope_assessment.as_str(),
                response.gating_outcome.as_str(),
                detail_json,
                now
            ],
        )?;
        tx.execute(
            "UPDATE conversation_turns
             SET status = 'evaluated', failure_reason = NULL, gating_outcome = ?2, updated_at = ?3
             WHERE id = ?1",
            params![student.id, response.gating_outcome.as_str(), now],
        )?;
        touch_session(&tx, &student.session_id, &now)?;
        let student = get_turn_in(&tx, student_turn_id)?;
        let instructor = get_turn_in(&tx, &id)?;
        tx.commit()?;
        Ok((student, instructor))
    }

    /// After an unclean shutdown, any `pending` student turn has no request in
    /// flight. Mark them failed (retryable) so the UI offers a safe retry.
    pub fn recover_interrupted(&mut self) -> StoreResult<usize> {
        Ok(self.conn.execute(
            "UPDATE conversation_turns
             SET status = 'failed', failure_reason = 'interrupted: the app closed before feedback arrived', updated_at = ?1
             WHERE role = 'student' AND status = 'pending'",
            [now_utc()],
        )?)
    }

    /// Off-topic and prohibited student turns for a profile since a timestamp.
    pub fn misuse_counts(&self, profile_id: &str, since: &str) -> StoreResult<MisuseCounts> {
        let (off_topic, prohibited): (u32, u32) = self.conn.query_row(
            "SELECT
                COALESCE(SUM(t.scope_category = 'off_topic'), 0),
                COALESCE(SUM(t.scope_category = 'prohibited'), 0)
             FROM conversation_turns t
             JOIN conversation_sessions s ON s.id = t.session_id
             WHERE s.profile_id = ?1 AND t.role = 'student' AND t.created_at >= ?2",
            params![profile_id, since],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok(MisuseCounts {
            off_topic,
            prohibited,
        })
    }
}

const SESSION_COLUMNS: &str =
    "id, profile_id, course_id, course_version, lesson_id, lesson_version, status, created_at, updated_at";

const TURN_COLUMNS: &str = "id, session_id, seq, role, content, status, responds_to_turn_id, instructor_mode, provider, model, scope_category, gating_outcome, failure_reason, attempt_count, feedback_json, created_at, updated_at";

fn session_from_row(r: &Row<'_>) -> rusqlite::Result<Session> {
    Ok(Session {
        id: r.get(0)?,
        profile_id: r.get(1)?,
        course_id: r.get(2)?,
        course_version: r.get(3)?,
        lesson_id: r.get(4)?,
        lesson_version: r.get(5)?,
        status: r.get(6)?,
        created_at: r.get(7)?,
        updated_at: r.get(8)?,
    })
}

/// A turn as stored, before enum strings are validated.
struct RawTurn {
    id: String,
    session_id: String,
    seq: i64,
    role: String,
    content: String,
    status: String,
    responds_to_turn_id: Option<String>,
    instructor_mode: Option<String>,
    provider: Option<String>,
    model: Option<String>,
    scope_category: Option<String>,
    gating_outcome: Option<String>,
    failure_reason: Option<String>,
    attempt_count: i64,
    feedback_json: Option<String>,
    created_at: String,
    updated_at: String,
}

fn raw_turn_from_row(r: &Row<'_>) -> rusqlite::Result<RawTurn> {
    Ok(RawTurn {
        id: r.get(0)?,
        session_id: r.get(1)?,
        seq: r.get(2)?,
        role: r.get(3)?,
        content: r.get(4)?,
        status: r.get(5)?,
        responds_to_turn_id: r.get(6)?,
        instructor_mode: r.get(7)?,
        provider: r.get(8)?,
        model: r.get(9)?,
        scope_category: r.get(10)?,
        gating_outcome: r.get(11)?,
        failure_reason: r.get(12)?,
        attempt_count: r.get(13)?,
        feedback_json: r.get(14)?,
        created_at: r.get(15)?,
        updated_at: r.get(16)?,
    })
}

fn parse_opt<T>(
    value: Option<String>,
    parse: fn(&str) -> Option<T>,
    what: &str,
) -> StoreResult<Option<T>> {
    value
        .map(|v| parse(&v).ok_or_else(|| StoreError::Corrupt(format!("{what} '{v}'"))))
        .transpose()
}

impl RawTurn {
    fn into_turn(self) -> StoreResult<Turn> {
        Ok(Turn {
            role: TurnRole::parse(&self.role)
                .ok_or_else(|| StoreError::Corrupt(format!("role '{}'", self.role)))?,
            status: TurnStatus::parse(&self.status)
                .ok_or_else(|| StoreError::Corrupt(format!("status '{}'", self.status)))?,
            instructor_mode: parse_opt(
                self.instructor_mode,
                InstructorMode::parse,
                "instructor mode",
            )?,
            scope_category: parse_opt(self.scope_category, ScopeCategory::parse, "scope")?,
            gating_outcome: parse_opt(self.gating_outcome, GatingOutcome::parse, "gating outcome")?,
            id: self.id,
            session_id: self.session_id,
            seq: self.seq,
            content: self.content,
            responds_to_turn_id: self.responds_to_turn_id,
            provider: self.provider,
            model: self.model,
            failure_reason: self.failure_reason,
            attempt_count: self.attempt_count,
            feedback_json: self.feedback_json,
            created_at: self.created_at,
            updated_at: self.updated_at,
        })
    }
}

fn get_turn_in(conn: &Connection, turn_id: &str) -> StoreResult<Turn> {
    conn.query_row(
        &format!("SELECT {TURN_COLUMNS} FROM conversation_turns WHERE id = ?1"),
        [turn_id],
        raw_turn_from_row,
    )
    .optional()?
    .ok_or_else(|| StoreError::NotFound(format!("turn {turn_id}")))?
    .into_turn()
}

fn next_seq(tx: &Transaction<'_>, session_id: &str) -> StoreResult<i64> {
    Ok(tx.query_row(
        "SELECT COALESCE(MAX(seq), 0) + 1 FROM conversation_turns WHERE session_id = ?1",
        [session_id],
        |r| r.get(0),
    )?)
}

fn touch_session(tx: &Transaction<'_>, session_id: &str, now: &str) -> StoreResult<()> {
    let changed = tx.execute(
        "UPDATE conversation_sessions SET updated_at = ?2 WHERE id = ?1",
        params![session_id, now],
    )?;
    if changed == 0 {
        return Err(StoreError::NotFound(format!("session {session_id}")));
    }
    Ok(())
}

fn require_awaiting_feedback(turn: &Turn) -> StoreResult<()> {
    if turn.role != TurnRole::Student {
        return Err(StoreError::InvalidState(
            "only student turns receive feedback".into(),
        ));
    }
    match turn.status {
        TurnStatus::Pending | TurnStatus::Failed => Ok(()),
        _ => Err(StoreError::InvalidState(
            "this message has already received feedback".into(),
        )),
    }
}
