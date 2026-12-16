# Market Risk Lab — Implementation Roadmap

**Status:** Proposed delivery plan  
**Date:** 2026-12-15  
**Target:** Windows-first local-first desktop MVP for VIX & Market Risk

## Guiding approach

Build a thin, working vertical slice early. Do not build a large framework before proving the most important learner journey:

**Open a lesson → explain an idea in the narrative window → receive meaningful AI feedback → make a simulated decision → save and resume the learning record.**

Keep the course content, deterministic simulation engine, and AI provider integration as separate components. Ship the smallest complete learning experience before adding accounts, synchronization, live data, or additional courses.

Timings below are planning estimates, not delivery commitments. They assume one primary developer with AI-assisted development and periodic technical review.

## Phase 0 — Product and engineering foundations

**Estimate:** 1–2 weeks

### Work
- Confirm the architecture in `docs/architecture.md`.
- Define MVP user journeys and acceptance criteria.
- Confirm supported Windows versions and minimum hardware.
- Select the first AI provider after reviewing API pricing, data retention, privacy controls, and terms.
- Define the AI gateway hosting approach and operating budget.
- Decide application identity, installer/update approach, and initial privacy notice.
- Create repository structure and development conventions.
- Establish Rust formatting, linting, TypeScript linting, dependency review, and automated test workflows.

### Deliverables
- Architecture decision record.
- MVP scope and acceptance checklist.
- Initial repository skeleton.
- AI provider evaluation and cost assumptions.
- Privacy/data-flow statement.

### Exit criteria
Architecture and product boundaries are agreed; no shared AI secret will be shipped in the desktop app; local student data is explicitly separated from cloud inference.

## Phase 1 — Desktop shell and local persistence

**Estimate:** 2–3 weeks

### Work
- Create Tauri 2 desktop shell with React and TypeScript.
- Establish Rust workspace and application command boundary.
- Create SQLite database and migration framework.
- Implement local profile/settings, course catalog, lesson progress, and session persistence.
- Add backup/export and restore foundations.
- Package one Markdown lesson and render it in the desktop UI.

### Deliverables
- Launchable Windows development build.
- Local SQLite database.
- Versioned database migrations.
- Markdown lesson reader.
- Basic progress view.
- Local backup/export prototype.

### Exit criteria
A learner can install/run the development build, read a lesson offline, close the app, reopen it, and resume with progress intact.

## Phase 2 — Narrative AI instructor

**Estimate:** 3–4 weeks

### Work
- Implement the secured AI gateway.
- Keep provider credentials exclusively on the server.
- Implement a provider-neutral Rust instructor interface.
- Define versioned system instructions and lesson-specific instructor context.
- Implement narrative conversation UI and locally persisted turns.
- Enforce meaningful feedback after every student response.
- Support focused follow-up questions, hints, correction, learner revision, and question handling.
- Add retry behavior and preserve unsent responses when offline.
- Add request-size limits, authentication, rate limits, and minimal non-content operational logging.
- Build instructor test conversations for correct, partial, incorrect, uncertain, and off-topic answers.

### Deliverables
- Working narrative tutor for Lesson 1.
- AI gateway with protected credentials.
- Locally saved conversations and feedback.
- Error/retry behavior.
- Instructor behavior test set and review checklist.

### Exit criteria
Every submitted student response receives a substantive instructor response before a gated lesson advances. The learner can close and reopen the application and continue the same conversation. Provider failure never loses the student's draft.

## Phase 3 — Course engine and assessment evidence

**Estimate:** 2–3 weeks

### Work
- Define structured lesson metadata and learning-objective identifiers.
- Load course and lesson versions from packaged Markdown/content files.
- Implement objective progress and lesson completion rules.
- Store feedback and assessment evidence against lesson versions.
- Add supplementary knowledge checks without allowing MC-only completion of major objectives.
- Implement learner-facing progress and misconception review.
- Add printable lesson and study-note export.

### Deliverables
- Course engine.
- Version-aware lesson records.
- Objective tracking.
- Narrative-first lesson flow.
- Progress dashboard.
- PDF/print export path.

### Exit criteria
A learner can complete the first instructional sequence, see evidence of demonstrated understanding, and revisit prior feedback without losing the original lesson version context.

## Phase 4 — Deterministic portfolio simulation

**Estimate:** 3–5 weeks

### Work
- Implement core portfolio and position domain models in Rust.
- Implement cash, equity, option, and futures transaction records needed by the first scenarios.
- Implement deterministic valuation and P&L calculations.
- Separate realized and unrealized P&L and hedge P&L from underlying portfolio P&L.
- Implement scenario events and controlled state transitions.
- Add auditable calculation inputs and reconciliation reports.
- Build portfolio views and decision journal integration.
- Create independent test fixtures for option payoffs, futures P&L, Greeks approximations where used, hedge sizing, and account reconciliation.

### Deliverables
- Hypothetical portfolio simulator.
- Position and transaction history.
- Decision journal.
- Scenario event engine.
- Portfolio value and P&L views.
- Calculation test suite.

### Exit criteria
The initial capstone portfolio can be advanced through a multi-round scenario with reproducible results. All account values reconcile, assumptions are visible, and no AI-generated text can mutate authoritative portfolio calculations.

## Phase 5 — Complete first-course pilot

**Estimate:** 3–4 weeks

### Work
- Integrate the approved VIX & Market Risk lessons and scenario sequence.
- Complete Lesson 1 through the initial pilot standard, then add the next lessons in dependency order.
- Validate technical claims, source references, and calculation examples.
- Test narrative tutor behavior against a rubric.
- Conduct internal usability testing and a small private learner pilot.
- Collect feedback on comprehension, pacing, interface usability, and instructor usefulness.
- Fix defects and refine lesson instructions.

### Deliverables
- Private pilot build.
- Pilot course content package.
- Test and review results.
- Prioritized defect and improvement backlog.

### Exit criteria
Pilot learners can complete the intended learning path; feedback is consistently useful; key technical calculations pass validation; student records survive backup/restore testing.

## Phase 6 — Public release readiness

**Estimate:** 2–3 weeks

### Work
- Complete installer packaging, signing, and secure update mechanism.
- Add privacy notice, terms, educational-risk disclosures, and AI usage disclosures.
- Add crash/error reporting that avoids collecting student narrative content by default.
- Review AI costs, rate limits, and abuse controls.
- Review dependencies and software licenses.
- Test clean installation, upgrade, uninstall, backup, and restore.
- Publish user guide and support process.
- Decide course content licensing and repository licensing before inviting public contributions or reuse.

### Deliverables
- Release candidate.
- Signed installer and update process.
- Privacy and user documentation.
- Release checklist and support process.

### Exit criteria
A new learner can install the app, understand the AI/data boundary, complete the core course experience, and recover their local learning record from backup.

## Later roadmap — deliberately deferred

### Optional cloud synchronization
Add only after the local-first pilot demonstrates demand. Requires account management, encrypted sync, conflict resolution, deletion propagation, account recovery, and clear consent. Decision journals and simulation history must not be silently overwritten during conflicts.

### Live market data
Evaluate vendors, licensing, entitlements, delayed versus real-time data, historical coverage, and redistribution rights. Preserve a strict distinction between live data and hypothetical teaching scenarios.

### Additional AI providers or local models
Add adapters only when a real use case justifies them. A local model may improve offline availability but has hardware, installation, quality, and support costs.

### macOS and Linux
Keep the application portable from the start, then test and package each platform when there is a clear pilot or market need.

### Additional courses
Use the same course engine and lesson format, but require separate content validation and pilot testing for each course.

## Priority order

1. Reliable local student records and backup.
2. High-quality narrative AI instructor with feedback on every response.
3. Accurate and auditable simulation calculations.
4. Strong VIX & Market Risk course content.
5. Smooth installation and updates.
6. Optional synchronization and live-data expansion only after validation.

## Project management checkpoints

Maintain these workstreams in GitHub:
- Product and UX.
- Desktop application and persistence.
- AI gateway and instructor behavior.
- Course content and instructional quality.
- Simulation engine and calculation validation.
- Privacy, security, packaging, and release.

Each substantial feature should have acceptance criteria and tests. Prefer small vertical slices and reviewable pull requests over large, speculative implementation batches.
