//! Live instructor provider: a blocking HTTPS client for the secured AI
//! instructor gateway (`services/ai-gateway`).
//!
//! The desktop app never holds a provider API key. It holds only a revocable
//! per-installation token, which the shell keeps in the OS credential store
//! and passes in here. The gateway owns the instructor policy, the approved
//! lesson text, scope gating, and the provider credential.

use crate::instructor::{
    FeedbackDetail, InstructorProvider, InstructorRequest, InstructorResponse, ProviderError,
};
use crate::model::{GatingOutcome, InstructorMode, ScopeCategory, TurnRole};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;

/// Upper bound on one instructor request, covering the gateway's classifier
/// and instructor calls plus one provider retry.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const STATUS_TIMEOUT: Duration = Duration::from_secs(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Largest gateway response body accepted.
const MAX_RESPONSE_BYTES: u64 = 256 * 1024;
/// Longest gateway error message shown to the learner.
const MAX_ERROR_MESSAGE_CHARS: usize = 300;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GatewayConfigError {
    #[error("the gateway address must start with https:// (http:// is allowed only for localhost testing)")]
    InsecureUrl,
    #[error("the gateway address is not a valid URL")]
    InvalidUrl,
    #[error("the installation token is not in the expected format (it starts with mrl_)")]
    InvalidToken,
}

/// Validates and normalizes a gateway base URL, e.g.
/// `https://mrl-ai-gateway.example.workers.dev`.
pub fn normalize_gateway_url(raw: &str) -> Result<String, GatewayConfigError> {
    let url = raw.trim();
    let (scheme, rest) = if let Some(rest) = url.strip_prefix("https://") {
        ("https://", rest)
    } else if let Some(rest) = url.strip_prefix("http://") {
        let host = rest.split(['/', ':']).next().unwrap_or("");
        if host != "localhost" && host != "127.0.0.1" {
            return Err(GatewayConfigError::InsecureUrl);
        }
        ("http://", rest)
    } else {
        return Err(GatewayConfigError::InsecureUrl);
    };
    let rest = rest.trim_end_matches('/');
    let valid = !rest.is_empty()
        && rest.len() <= 200
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._:/".contains(c))
        && !rest.starts_with(['.', '-', ':', '/']);
    if !valid {
        return Err(GatewayConfigError::InvalidUrl);
    }
    Ok(format!("{scheme}{rest}"))
}

/// Checks the shape of an installation token (`mrl_` + 43 base64url chars).
pub fn validate_token(raw: &str) -> Result<String, GatewayConfigError> {
    let token = raw.trim();
    let body = token
        .strip_prefix("mrl_")
        .ok_or(GatewayConfigError::InvalidToken)?;
    if body.len() == 43
        && body
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        Ok(token.to_string())
    } else {
        Err(GatewayConfigError::InvalidToken)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireTurn<'a> {
    role: TurnRole,
    content: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireRequest<'a> {
    course_id: &'a str,
    lesson_id: &'a str,
    lesson_version: &'a str,
    student_message: &'a str,
    recent_turns: Vec<WireTurn<'a>>,
    local_scope: ScopeCategory,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireDetail {
    accurate: Vec<String>,
    to_refine: Vec<String>,
    follow_up_question: Option<String>,
    flagged_for_review: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireResponse {
    feedback: String,
    detail: WireDetail,
    live: bool,
    provider: String,
    model: Option<String>,
    scope_assessment: ScopeCategory,
    gating_outcome: GatingOutcome,
}

#[derive(Deserialize)]
struct WireErrorBody {
    error: WireError,
}

#[derive(Deserialize)]
struct WireError {
    code: String,
    message: String,
}

/// What the gateway reports about this installation and its configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GatewayStatus {
    pub installation: String,
    /// False when the gateway runs its local test mock (not AI).
    pub live: bool,
    pub provider: String,
    pub instructor_model: String,
}

/// Instructor provider backed by the secured gateway.
pub struct GatewayInstructor {
    agent: ureq::Agent,
    base_url: String,
    token: String,
}

impl GatewayInstructor {
    pub fn new(base_url: &str, token: &str) -> Result<Self, GatewayConfigError> {
        let base_url = normalize_gateway_url(base_url)?;
        let token = validate_token(token)?;
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_connect(Some(CONNECT_TIMEOUT))
            .user_agent(concat!("MarketRiskLab/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        Ok(Self {
            agent,
            base_url,
            token,
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    fn auth_header(&self) -> String {
        format!("Bearer {}", self.token)
    }

    /// Verifies the token and reads the gateway's configuration.
    pub fn status(&self) -> Result<GatewayStatus, ProviderError> {
        let response = self
            .agent
            .get(format!("{}/v1/status", self.base_url))
            .header("Authorization", self.auth_header())
            .config()
            .timeout_global(Some(STATUS_TIMEOUT))
            .build()
            .call()
            .map_err(transport_error)?;
        read_json(response)
    }
}

fn transport_error(err: ureq::Error) -> ProviderError {
    match err {
        ureq::Error::Timeout(_) => ProviderError::Timeout,
        other => {
            ProviderError::Unavailable(format!("could not reach the instructor gateway ({other})"))
        }
    }
}

fn truncate(text: &str) -> String {
    let mut out: String = text.chars().take(MAX_ERROR_MESSAGE_CHARS).collect();
    if text.chars().count() > MAX_ERROR_MESSAGE_CHARS {
        out.push('…');
    }
    out
}

fn read_json<T: serde::de::DeserializeOwned>(
    mut response: ureq::http::Response<ureq::Body>,
) -> Result<T, ProviderError> {
    let status = response.status().as_u16();
    let text = response
        .body_mut()
        .with_config()
        .limit(MAX_RESPONSE_BYTES)
        .read_to_string()
        .map_err(|e| {
            ProviderError::InvalidResponse(format!("unreadable gateway response ({e})"))
        })?;
    if (200..300).contains(&status) {
        return serde_json::from_str(&text).map_err(|_| {
            ProviderError::InvalidResponse("unexpected gateway response format".into())
        });
    }
    let message = serde_json::from_str::<WireErrorBody>(&text)
        .map(|b| format!("{} [{}]", truncate(&b.error.message), b.error.code))
        .unwrap_or_else(|_| format!("the instructor gateway returned HTTP {status}"));
    Err(ProviderError::Unavailable(message))
}

impl InstructorProvider for GatewayInstructor {
    fn mode(&self) -> InstructorMode {
        InstructorMode::Live
    }

    fn respond(&self, request: &InstructorRequest) -> Result<InstructorResponse, ProviderError> {
        let ctx = &request.context;
        let body = WireRequest {
            course_id: &ctx.course_id,
            lesson_id: &ctx.lesson_id,
            lesson_version: &ctx.lesson_version,
            student_message: &request.student_message,
            recent_turns: ctx
                .recent_turns
                .iter()
                .map(|t| WireTurn {
                    role: t.role,
                    content: &t.content,
                })
                .collect(),
            local_scope: request.local_scope,
        };
        let response = self
            .agent
            .post(format!("{}/v1/instructor/respond", self.base_url))
            .header("Authorization", self.auth_header())
            .config()
            .timeout_global(Some(REQUEST_TIMEOUT))
            .build()
            .send_json(&body)
            .map_err(transport_error)?;
        let wire: WireResponse = read_json(response)?;
        Ok(InstructorResponse {
            feedback: wire.feedback,
            detail: FeedbackDetail {
                accurate: wire.detail.accurate,
                to_refine: wire.detail.to_refine,
                follow_up_question: wire.detail.follow_up_question,
                flagged_for_review: wire.detail.flagged_for_review,
            },
            // The gateway's local test mock is not AI and must not be labeled as such.
            mode: if wire.live {
                InstructorMode::Live
            } else {
                InstructorMode::Demo
            },
            provider: wire.provider,
            model: wire.model,
            scope_assessment: wire.scope_assessment,
            gating_outcome: wire.gating_outcome,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instructor::{ContextTurn, InstructorContext};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::thread;

    const TOKEN: &str = "mrl_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

    #[test]
    fn accepts_https_and_localhost_only() {
        assert_eq!(
            normalize_gateway_url(" https://mrl.example.workers.dev/ ").unwrap(),
            "https://mrl.example.workers.dev"
        );
        assert!(normalize_gateway_url("http://localhost:8787").is_ok());
        assert!(normalize_gateway_url("http://127.0.0.1:8787").is_ok());
        assert_eq!(
            normalize_gateway_url("http://example.com"),
            Err(GatewayConfigError::InsecureUrl)
        );
        assert_eq!(
            normalize_gateway_url("ftp://example.com"),
            Err(GatewayConfigError::InsecureUrl)
        );
        assert_eq!(
            normalize_gateway_url("https://exa mple.com"),
            Err(GatewayConfigError::InvalidUrl)
        );
        assert_eq!(
            normalize_gateway_url("https://"),
            Err(GatewayConfigError::InvalidUrl)
        );
    }

    #[test]
    fn validates_token_shape() {
        assert_eq!(validate_token(&format!(" {TOKEN} ")).unwrap(), TOKEN);
        assert!(validate_token("mrl_short").is_err());
        assert!(validate_token("sk-ant-api-key-should-never-go-here").is_err());
    }

    /// Serves one HTTP request with a canned response; returns the raw request.
    fn serve_once(status: u16, body: &'static str) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut content_length = 0usize;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    content_length = v.trim().parse().unwrap();
                }
                head.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut buf = vec![0; content_length];
            reader.read_exact(&mut buf).unwrap();
            let mut stream = stream;
            write!(
                stream,
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
            head + &String::from_utf8(buf).unwrap()
        });
        (url, handle)
    }

    fn request() -> InstructorRequest {
        InstructorRequest {
            context: InstructorContext {
                course_id: "vix-and-market-risk".into(),
                lesson_id: "vix-01-what-vix-measures".into(),
                lesson_version: "0.1.0".into(),
                guided_practice: "not sent to the gateway".into(),
                recent_turns: vec![ContextTurn {
                    role: TurnRole::Student,
                    content: "earlier".into(),
                }],
            },
            student_message: "The VIX rose from 19 to 23.".into(),
            local_scope: ScopeCategory::InScope,
        }
    }

    #[test]
    fn maps_a_gateway_reply_to_an_instructor_response() {
        let (url, server) = serve_once(
            200,
            r#"{"feedback":"Good.","detail":{"accurate":["a"],"toRefine":[],"followUpQuestion":"Why?","flaggedForReview":false},"live":true,"provider":"anthropic","model":"claude-haiku-5-5","scopeAssessment":"in_scope","gatingOutcome":"answered","requestId":"r"}"#,
        );
        let gw = GatewayInstructor::new(&url, TOKEN).unwrap();
        let r = gw.respond(&request()).unwrap();
        assert_eq!(r.mode, InstructorMode::Live);
        assert_eq!(r.model.as_deref(), Some("claude-haiku-5-5"));
        assert_eq!(r.detail.follow_up_question.as_deref(), Some("Why?"));
        assert_eq!(r.gating_outcome, GatingOutcome::Answered);

        let sent = server.join().unwrap();
        let (head, body) = sent.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("POST /v1/instructor/respond"));
        assert!(head.to_ascii_lowercase().contains(&format!(
            "authorization: bearer {}",
            TOKEN.to_ascii_lowercase()
        )));
        let json: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(json["studentMessage"], "The VIX rose from 19 to 23.");
        assert_eq!(json["lessonVersion"], "0.1.0");
        assert_eq!(
            json["recentTurns"],
            serde_json::json!([{"role": "student", "content": "earlier"}])
        );
        assert_eq!(json["localScope"], "in_scope");
        // Only the fields the gateway expects are sent.
        assert_eq!(json.as_object().unwrap().len(), 6);
        assert!(!body.contains("not sent to the gateway"));
    }

    #[test]
    fn labels_the_gateway_mock_as_not_live() {
        let (url, server) = serve_once(
            200,
            r#"{"feedback":"mock","detail":{"accurate":[],"toRefine":[],"followUpQuestion":null,"flaggedForReview":false},"live":false,"provider":"gateway-mock","model":"mock","scopeAssessment":"in_scope","gatingOutcome":"answered","requestId":"r"}"#,
        );
        let r = GatewayInstructor::new(&url, TOKEN)
            .unwrap()
            .respond(&request())
            .unwrap();
        assert_eq!(r.mode, InstructorMode::Demo);
        server.join().unwrap();
    }

    #[test]
    fn surfaces_gateway_errors_as_retryable_failures() {
        let (url, server) = serve_once(
            429,
            r#"{"error":{"code":"hourly_limit","message":"You have reached this hour's limit.","retryable":true}}"#,
        );
        let err = GatewayInstructor::new(&url, TOKEN)
            .unwrap()
            .respond(&request())
            .unwrap_err();
        assert_eq!(
            err,
            ProviderError::Unavailable("You have reached this hour's limit. [hourly_limit]".into())
        );
        server.join().unwrap();
    }

    #[test]
    fn rejects_malformed_success_bodies() {
        let (url, server) = serve_once(200, r#"{"feedback":"missing fields"}"#);
        let err = GatewayInstructor::new(&url, TOKEN)
            .unwrap()
            .respond(&request())
            .unwrap_err();
        assert!(matches!(err, ProviderError::InvalidResponse(_)));
        server.join().unwrap();
    }

    #[test]
    fn reports_an_unreachable_gateway() {
        // Bind then drop, so nothing listens on the port.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let err = GatewayInstructor::new(&format!("http://127.0.0.1:{port}"), TOKEN)
            .unwrap()
            .status()
            .unwrap_err();
        assert!(matches!(err, ProviderError::Unavailable(_)));
    }
}
