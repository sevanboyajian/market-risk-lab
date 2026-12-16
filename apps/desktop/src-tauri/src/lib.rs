//! Tauri shell: wires the `mrl-core` lesson service into a small set of typed
//! commands. The webview gets no filesystem, shell, or SQL access; everything
//! goes through the commands below.

mod credentials;

use mrl_core::demo::DemoInstructor;
use mrl_core::gateway::GatewayInstructor;
use mrl_core::gating::MisuseThresholds;
use mrl_core::instructor::InstructorProvider;
use mrl_core::lesson::{parse_lesson, Lesson, LessonMeta};
use mrl_core::model::{InstructorMode, Turn};
use mrl_core::service::{FeedbackResult, LessonService, ServiceError, SessionView};
use mrl_core::store::Store;
use serde::Serialize;
use std::sync::{Arc, Mutex};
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

// Non-secret settings stored in SQLite. The gateway token is never stored
// there: it lives in the OS credential store (see `credentials`).
const SETTING_GATEWAY_URL: &str = "gateway_url";
const SETTING_GATEWAY_MODEL: &str = "gateway_instructor_model";
/// "true" when the gateway reported a real AI provider, "false" for its test mock.
const SETTING_GATEWAY_IS_AI: &str = "gateway_is_ai";
const SETTING_INSTRUCTOR_MODE: &str = "instructor_mode";

struct AppState {
    service: Arc<LessonService>,
    demo: Arc<DemoInstructor>,
    /// The configured gateway client, if this installation is connected.
    live: Mutex<Option<Arc<GatewayInstructor>>>,
    /// Why Live AI is unavailable, when it is.
    live_problem: Mutex<Option<String>>,
    database_path: String,
}

/// Error shape returned to the UI.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CommandError {
    /// One of: input, store, busy, provider, config, internal.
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

impl CommandError {
    fn config(message: impl Into<String>) -> Self {
        Self {
            kind: "config",
            message: message.into(),
            turn: None,
        }
    }

    fn internal(message: impl Into<String>) -> Self {
        Self {
            kind: "internal",
            message: message.into(),
            turn: None,
        }
    }
}

type CommandResult<T> = Result<T, CommandError>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    app_version: &'static str,
    instructor_mode: InstructorMode,
    /// True when a gateway address and token are configured on this computer.
    live_available: bool,
    live_unavailable_reason: String,
    live_gateway_url: Option<String>,
    /// Instructor model the gateway reported when this computer connected.
    live_model: Option<String>,
    /// False when the gateway runs its local test mock: its replies are not AI.
    live_is_ai: bool,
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

fn lock<T>(m: &Mutex<T>) -> Result<std::sync::MutexGuard<'_, T>, CommandError> {
    m.lock()
        .map_err(|_| CommandError::internal("internal lock poisoned"))
}

fn build_info(state: &AppState) -> CommandResult<AppInfo> {
    let live = lock(&state.live)?.clone();
    let reason = lock(&state.live_problem)?.clone().unwrap_or_else(|| {
        "Connect this computer to the course's AI gateway to use the Live AI instructor.".into()
    });
    Ok(AppInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        instructor_mode: state.service.instructor_mode(),
        live_available: live.is_some(),
        live_unavailable_reason: if live.is_some() {
            String::new()
        } else {
            reason
        },
        live_gateway_url: live.map(|g| g.base_url().to_string()),
        live_model: state.service.setting(SETTING_GATEWAY_MODEL)?,
        live_is_ai: state.service.setting(SETTING_GATEWAY_IS_AI)?.as_deref() == Some("true"),
        simulate_failure: state.demo.simulate_failure(),
        database_path: state.database_path.clone(),
    })
}

#[tauri::command]
fn app_info(state: State<'_, AppState>) -> CommandResult<AppInfo> {
    build_info(&state)
}

/// Verifies a gateway address and installation token, saves the token in the
/// OS credential store, and switches this installation to Live AI.
#[tauri::command]
async fn connect_live(
    state: State<'_, AppState>,
    gateway_url: String,
    token: String,
) -> CommandResult<AppInfo> {
    let gateway = Arc::new(
        GatewayInstructor::new(&gateway_url, &token)
            .map_err(|e| CommandError::config(e.to_string()))?,
    );
    let probe = Arc::clone(&gateway);
    let status = tauri::async_runtime::spawn_blocking(move || probe.status())
        .await
        .map_err(|e| CommandError::internal(e.to_string()))?
        .map_err(|e| CommandError::config(format!("Could not connect: {e}")))?;
    if status.installation != "active" {
        return Err(CommandError::config(
            "The gateway does not accept this installation token.",
        ));
    }
    credentials::save_token(token.trim()).map_err(CommandError::config)?;
    let service = &state.service;
    service.set_setting(SETTING_GATEWAY_URL, Some(gateway.base_url()))?;
    service.set_setting(SETTING_GATEWAY_MODEL, Some(&status.instructor_model))?;
    service.set_setting(
        SETTING_GATEWAY_IS_AI,
        Some(if status.live { "true" } else { "false" }),
    )?;
    service.set_setting(SETTING_INSTRUCTOR_MODE, Some(InstructorMode::Live.as_str()))?;
    service.set_provider(gateway.clone())?;
    *lock(&state.live)? = Some(gateway);
    *lock(&state.live_problem)? = None;
    build_info(&state)
}

/// Chooses between the Demo instructor and the configured Live AI instructor.
#[tauri::command]
fn set_instructor_mode(state: State<'_, AppState>, mode: InstructorMode) -> CommandResult<AppInfo> {
    let provider: Arc<dyn InstructorProvider> = match mode {
        InstructorMode::Demo => state.demo.clone(),
        InstructorMode::Live => match lock(&state.live)?.clone() {
            Some(gateway) => gateway,
            None => {
                return Err(CommandError::config(
                    "Live AI is not connected on this computer.",
                ))
            }
        },
    };
    state.service.set_provider(provider)?;
    state
        .service
        .set_setting(SETTING_INSTRUCTOR_MODE, Some(mode.as_str()))?;
    build_info(&state)
}

/// Removes the saved token and gateway settings and returns to Demo mode.
#[tauri::command]
fn disconnect_live(state: State<'_, AppState>) -> CommandResult<AppInfo> {
    credentials::delete_token().map_err(CommandError::config)?;
    let service = &state.service;
    service.set_provider(state.demo.clone())?;
    service.set_setting(SETTING_GATEWAY_URL, None)?;
    service.set_setting(SETTING_GATEWAY_MODEL, None)?;
    service.set_setting(SETTING_GATEWAY_IS_AI, None)?;
    service.set_setting(SETTING_INSTRUCTOR_MODE, Some(InstructorMode::Demo.as_str()))?;
    *lock(&state.live)? = None;
    build_info(&state)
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

/// Rebuilds the gateway client from saved settings and the credential store.
/// Makes no network call, so startup works offline.
fn restore_live(service: &LessonService) -> (Option<Arc<GatewayInstructor>>, Option<String>) {
    let url = match service.setting(SETTING_GATEWAY_URL) {
        Ok(Some(url)) => url,
        Ok(None) => return (None, None),
        Err(e) => return (None, Some(format!("Could not read Live AI settings: {e}"))),
    };
    let token =
        match credentials::load_token() {
            Ok(Some(token)) => token,
            Ok(None) => return (
                None,
                Some(
                    "The saved Live AI connection has no token on this computer. Connect again."
                        .into(),
                ),
            ),
            Err(e) => return (None, Some(e)),
        };
    match GatewayInstructor::new(&url, &token) {
        Ok(gateway) => (Some(Arc::new(gateway)), None),
        Err(e) => (
            None,
            Some(format!("Saved Live AI settings are invalid: {e}")),
        ),
    }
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

    let (live, live_problem) = restore_live(&service);
    let wants_live = service
        .setting(SETTING_INSTRUCTOR_MODE)
        .map_err(|e| e.to_string())?
        .as_deref()
        == Some(InstructorMode::Live.as_str());
    if let (true, Some(gateway)) = (wants_live, &live) {
        service
            .set_provider(gateway.clone())
            .map_err(|e| e.to_string())?;
    }
    Ok(AppState {
        service: Arc::new(service),
        demo,
        live: Mutex::new(live),
        live_problem: Mutex::new(live_problem),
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
            set_simulate_failure,
            connect_live,
            set_instructor_mode,
            disconnect_live
        ])
        .run(tauri::generate_context!())
        .expect("error while running Market Risk Lab");
}
