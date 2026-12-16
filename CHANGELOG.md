# Changelog

All notable project and curriculum changes are recorded here. Dates use ISO 8601.

## 2026-12-16 — Live AI instructor gateway and desktop Live mode

- Added `services/ai-gateway`, a Cloudflare Worker that holds the provider key and applies the six gating layers of `docs/architecture.md` §5A: per-installation revocable tokens (hashed in D1), request limits, deterministic rules plus a scope classifier, a server-held instructor policy with the canonical Lesson 1 bundled at build time, structured output, output screening, and per-installation counters without student text. Configured for Claude Haiku 5.5 only (low-cost testing).
- Added a Live AI mode to the desktop app: connect with a gateway address and installation token (token kept in Windows Credential Manager), switch between Live and Demo, per-turn model labels, and SQLite migration 0002 for non-secret settings.
- Added a Linux end-to-end check (`scripts/e2e`) of the desktop app against the local gateway, including close and relaunch.
- Not yet done: deployment (needs the owner's accounts), instructor and red-team test sets against the real model, misuse thresholds.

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