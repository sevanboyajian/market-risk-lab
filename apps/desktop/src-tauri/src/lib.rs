//! Tauri shell: wires the `mrl-core` lesson service into a small set of typed
//! commands. The webview gets no filesystem, shell, or SQL access; everything
//! goes through the commands below.

use mrl_core::demo::DemoInstructor;
use mrl_core::gating::MisuseThresholds;
use mrl_core::lesson::{parse_lesson, Lesson, LessonMeta};
use mrl_core::model::{InstructorMode, Turn};
use mrl_core::service::{FeedbackResult, LessonService, ServiceError, SessionView};
use mrl_core::store::Store;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;
use tauri::{Manager, State};

/// Canonical Lesson 1, embedded at compile time from the course directory so
/// the app never carries a divergent copy.
const LESSON_1_SOURCE: &str =
    include_str!("../../../../courses/vix-and-market-risk/lessons/01-what-vix-measures.md");

/// Course package version recorded with each session (curriculum map v0.2, draft).
const COURSE_VERSION: &str = "0.2-draft";

/// Simulated latency for the demo instructor, so the pending state is visible.
const DEMO_DELAY: Duration = Duration::from_millis(1500);

const DATABASE_FILE: &str = "market-risk-lab.sqlite3";

struct AppState {
    service: Arc<LessonService>,
    demo: Arc<DemoInstructor>,
    database_path: String,
}

/// Error shape returned to the UI.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandError {
    /// One of: input, store, busy, provider, internal.
    kind: &'static str,
    message: String,
    /// For provider failures: the saved, retryable student turn.
    turn: Option<Box<Turn>>,
}

impl From<ServiceError> for CommandError {
    fn from(err: ServiceError) -> Self {
        let message = err.to_string();
        match err {
            ServiceError::Input(_) => Self {
                kind: "input",
                message,
                turn: None,
            },
            ServiceError::Store(_) => Self {
                kind: "store",
                message,
                turn: None,
            },
            ServiceError::Busy => Self {
                kind: "busy",
                message,
                turn: None,
            },
            ServiceError::Provider { turn, .. } => Self {
                kind: "provider",
                message,
                turn: Some(turn),
            },
            ServiceError::Poisoned => Self {
                kind: "internal",
                message,
                turn: None,
            },
        }
    }
}

type CommandResult<T> = Result<T, CommandError>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    app_version: &'static str,
    instructor_mode: InstructorMode,
    live_available: bool,
    live_unavailable_reason: &'static str,
    simulate_failure: bool,
    database_path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LessonPayload {
    meta: LessonMeta,
    title: String,
    body: String,
    guided_practice: Option<String>,
}

#[tauri::command]
fn app_info(state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        instructor_mode: state.service.instructor_mode(),
        live_available: false,
        live_unavailable_reason:
            "Live AI requires the secured instructor gateway, which is not configured yet.",
        simulate_failure: state.demo.simulate_failure(),
        database_path: state.database_path.clone(),
    }
}

#[tauri::command]
fn get_lesson(state: State<'_, AppState>) -> LessonPayload {
    let lesson: &Lesson = state.service.lesson();
    LessonPayload {
        meta: lesson.meta.clone(),
        title: lesson.title.clone(),
        body: lesson.body.clone(),
        guided_practice: lesson.guided_practice(),
    }
}

#[tauri::command]
fn open_session(state: State<'_, AppState>) -> CommandResult<SessionView> {
    Ok(state.service.open_session()?)
}

#[tauri::command]
fn submit_turn(
    state: State<'_, AppState>,
    session_id: String,
    text: String,
) -> CommandResult<Turn> {
    Ok(state.service.submit(&session_id, &text)?)
}

#[tauri::command]
async fn request_feedback(
    state: State<'_, AppState>,
    turn_id: String,
) -> CommandResult<FeedbackResult> {
    let service = state.service.clone();
    tauri::async_runtime::spawn_blocking(move || service.request_feedback(&turn_id))
        .await
        .map_err(|e| CommandError {
            kind: "internal",
            message: e.to_string(),
            turn: None,
        })?
        .map_err(CommandError::from)
}

/// Demo-only control for testing failure handling.
#[tauri::command]
fn set_simulate_failure(state: State<'_, AppState>, on: bool) -> bool {
    state.demo.set_simulate_failure(on);
    state.demo.simulate_failure()
}

fn init_state(app: &tauri::App) -> Result<AppState, Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    let database_path = data_dir.join(DATABASE_FILE);
    let store = Store::open(&database_path)?;
    let lesson = parse_lesson(LESSON_1_SOURCE)?;
    let demo = Arc::new(DemoInstructor::new(DEMO_DELAY));
    // Thresholds are deliberately unset until the course is fully developed.
    let service = LessonService::new(
        store,
        demo.clone(),
        lesson,
        COURSE_VERSION,
        MisuseThresholds::default(),
    )
    .map_err(|e| e.to_string())?;
    Ok(AppState {
        service: Arc::new(service),
        demo,
        database_path: database_path.display().to_string(),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let state = init_state(app)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            get_lesson,
            open_session,
            submit_turn,
            request_feedback,
            set_simulate_failure
        ])
        .run(tauri::generate_context!())
        .expect("error while running Market Risk Lab");
}
