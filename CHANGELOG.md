# Changelog

All notable project and curriculum changes are recorded here. Dates use ISO 8601.

## 2026-12-16 — Prototype 1 desktop app (Demo mode)

- Added the Rust workspace with `crates/mrl-core` (lesson loading, SQLite store with versioned migration, conversation workflow, provider-neutral instructor interface, Demo / Mock instructor, local scope classification) and its unit and integration tests.
- Added the Tauri 2 + React + TypeScript desktop app in `apps/desktop` with the Lesson 1 reader, persistent conversation, pending/failed/retry states, and Demo labeling.
- Added `docs/prototype-1-development.md` and `docs/prototype-1-hand-test-checklist.md`.

## 2026-12-16 — Instructor scope gating and documentation cleanup

- Added the absolute rule that the AI instructor must not be steered off-course or into harmful content, with a layered gating, interaction-tracking, and threshold-escalation design (`docs/architecture.md` §5A, `CLAUDE.md`, prototype spec §7). Threshold values remain undetermined until the course is fully developed.
- Added YAML front-matter version headers (`lesson_version: 0.1.0`) to Lessons 1 and 2 and documented the versioning rule.
- Corrected `docs/architecture.md` §5 to save the student turn before the AI request, matching the prototype specification.
- Removed literal `\n\n` text artifacts from Lesson 1 and `docs/instructional-design.md`.

## 2026-12-15 — Project foundation (draft)

- Established Market Risk Lab as a market-risk education project.
- Selected VIX & Market Risk as the first course.
- Adopted platform-independent Markdown as the canonical course-content format.
- Added the detailed curriculum map v0.2 as a working baseline.
- Defined the need for technical review, source reconciliation, hypothetical-data labeling, and learner piloting before public release.