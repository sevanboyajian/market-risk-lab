//! Loading canonical Markdown lessons and their version metadata.
//!
//! Each lesson file begins with a YAML front-matter block (see
//! `docs/architecture.md` §6). Only the flat `key: value` subset used by the
//! course files is supported; anything else is rejected rather than guessed.

use serde::Serialize;
use thiserror::Error;

/// Version metadata from a lesson's front matter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LessonMeta {
    pub course_id: String,
    pub lesson_id: String,
    pub lesson_number: u32,
    pub lesson_version: String,
}

/// A parsed lesson: metadata, title, and the Markdown body without front matter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lesson {
    pub meta: LessonMeta,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LessonError {
    #[error("lesson file does not start with a front-matter block")]
    MissingFrontMatter,
    #[error("front-matter block is not closed with '---'")]
    UnterminatedFrontMatter,
    #[error("front-matter line is not 'key: value': {0}")]
    MalformedLine(String),
    #[error("front matter is missing required key '{0}'")]
    MissingKey(&'static str),
    #[error("front-matter key '{key}' has an invalid value '{value}'")]
    InvalidValue { key: &'static str, value: String },
    #[error("lesson has no '# ' title heading")]
    MissingTitle,
}

/// Parses a lesson file. Accepts both LF and CRLF line endings, because a
/// Windows checkout may convert line endings.
pub fn parse_lesson(source: &str) -> Result<Lesson, LessonError> {
    let normalized = source.replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("---\n")
        .ok_or(LessonError::MissingFrontMatter)?;
    let end = rest
        .find("\n---\n")
        .ok_or(LessonError::UnterminatedFrontMatter)?;
    let header = &rest[..end];
    let body = rest[end + "\n---\n".len()..]
        .trim_start_matches('\n')
        .to_string();

    let mut course_id = None;
    let mut lesson_id = None;
    let mut lesson_number = None;
    let mut lesson_version = None;
    for line in header.lines().filter(|l| !l.trim().is_empty()) {
        let (key, value) = line
            .split_once(':')
            .ok_or_else(|| LessonError::MalformedLine(line.to_string()))?;
        let value = value.trim().to_string();
        match key.trim() {
            "course_id" => course_id = Some(value),
            "lesson_id" => lesson_id = Some(value),
            "lesson_number" => lesson_number = Some(value),
            "lesson_version" => lesson_version = Some(value),
            // Unknown keys are tolerated so authors can add metadata later.
            _ => {}
        }
    }

    let course_id = require_id("course_id", course_id)?;
    let lesson_id = require_id("lesson_id", lesson_id)?;
    let number_text = lesson_number.ok_or(LessonError::MissingKey("lesson_number"))?;
    let lesson_number = number_text
        .parse::<u32>()
        .map_err(|_| LessonError::InvalidValue {
            key: "lesson_number",
            value: number_text.clone(),
        })?;
    let lesson_version = lesson_version.ok_or(LessonError::MissingKey("lesson_version"))?;
    if !is_semver(&lesson_version) {
        return Err(LessonError::InvalidValue {
            key: "lesson_version",
            value: lesson_version,
        });
    }

    let title = body
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(|t| t.trim().to_string())
        .ok_or(LessonError::MissingTitle)?;

    Ok(Lesson {
        meta: LessonMeta {
            course_id,
            lesson_id,
            lesson_number,
            lesson_version,
        },
        title,
        body,
    })
}

fn require_id(key: &'static str, value: Option<String>) -> Result<String, LessonError> {
    let value = value.ok_or(LessonError::MissingKey(key))?;
    let valid = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if valid {
        Ok(value)
    } else {
        Err(LessonError::InvalidValue { key, value })
    }
}

fn is_semver(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

impl Lesson {
    /// The guided-practice scenario and learner prompt, taken verbatim from the
    /// lesson's "### Scenario" section up to the "**Response mode:**" line.
    pub fn guided_practice(&self) -> Option<String> {
        let start = self.body.find("### Scenario")?;
        let after_heading = &self.body[start + "### Scenario".len()..];
        let end = after_heading.find("**Response mode:**")?;
        Some(after_heading[..end].trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LESSON_1: &str =
        include_str!("../../../courses/vix-and-market-risk/lessons/01-what-vix-measures.md");
    const LESSON_2: &str = include_str!(
        "../../../courses/vix-and-market-risk/lessons/02-vix-futures-spot-forward-and-settlement.md"
    );

    #[test]
    fn parses_canonical_lesson_1() {
        let lesson = parse_lesson(LESSON_1).expect("lesson 1 parses");
        assert_eq!(lesson.meta.course_id, "vix-and-market-risk");
        assert_eq!(lesson.meta.lesson_id, "vix-01-what-vix-measures");
        assert_eq!(lesson.meta.lesson_number, 1);
        assert_eq!(lesson.meta.lesson_version, "0.1.0");
        assert_eq!(lesson.title, "Lesson 1 — What the VIX Measures");
        assert!(!lesson.body.starts_with("---"));
        assert!(
            !lesson.body.contains("\\n\\n"),
            "stray escaped newlines in lesson text"
        );
    }

    #[test]
    fn parses_canonical_lesson_2() {
        let lesson = parse_lesson(LESSON_2).expect("lesson 2 parses");
        assert_eq!(lesson.meta.lesson_number, 2);
    }

    #[test]
    fn extracts_guided_practice_scenario_verbatim() {
        let lesson = parse_lesson(LESSON_1).unwrap();
        let practice = lesson.guided_practice().expect("scenario present");
        assert!(practice.contains("VIX: rises from 19 to 23."));
        assert!(practice.contains("what does the move in VIX add to your understanding"));
        assert!(!practice.contains("Response mode"));
    }

    #[test]
    fn accepts_crlf_line_endings() {
        // Normalize first: a Windows checkout with core.autocrlf may already be CRLF.
        let crlf = LESSON_1.replace("\r\n", "\n").replace('\n', "\r\n");
        let lesson = parse_lesson(&crlf).unwrap();
        assert_eq!(lesson.meta.lesson_version, "0.1.0");
    }

    #[test]
    fn rejects_missing_front_matter() {
        assert_eq!(
            parse_lesson("# Title\n"),
            Err(LessonError::MissingFrontMatter)
        );
    }

    #[test]
    fn rejects_bad_version() {
        let src =
            "---\ncourse_id: c\nlesson_id: l\nlesson_number: 1\nlesson_version: v1\n---\n# T\n";
        assert!(matches!(
            parse_lesson(src),
            Err(LessonError::InvalidValue {
                key: "lesson_version",
                ..
            })
        ));
    }

    #[test]
    fn rejects_missing_key() {
        let src = "---\ncourse_id: c\nlesson_number: 1\nlesson_version: 1.0.0\n---\n# T\n";
        assert_eq!(parse_lesson(src), Err(LessonError::MissingKey("lesson_id")));
    }
}
