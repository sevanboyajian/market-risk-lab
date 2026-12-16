# Market Risk Lab — Technical Architecture

**Status:** Approved direction for the initial technical design  
**Date:** 2026-12-15  
**Product:** Market Risk Lab — VIX & Market Risk

## 1. Architecture decisions

| Decision | Initial direction |
|---|---|
| Product form | Desktop application |
| First supported platform | Windows 10/11, subject to final framework support matrix |
| Portability | Keep application and data layers portable to macOS and Linux |
| Application framework | Tauri 2 |
| Core application logic | Rust |
| User interface | TypeScript and React |
| Local persistence | SQLite |
| Course authoring | Markdown, independent of the application |
| AI instructor | Cloud-hosted model accessed through a provider-neutral API adapter |
| Student data | Local-first; cloud backup/synchronization optional and deferred |
| Market data | Initially curated/hypothetical scenario data; live data integration deferred |
| Hosting | Small secured AI gateway service; no central student database required for MVP |

The desktop application owns the student experience, course progression, simulation state, calculations, and local learning record. The AI provider supplies language-model inference. The AI provider is not the system of record for student progress.

## 2. Logical architecture

```text
┌────────────────────────────────────────────────────┐
│                 Desktop application                 │
│                                                    │
│  React + TypeScript UI                              │
│  Lessons | Narrative instructor | Journal | Lab    │
│                      │                             │
│              Tauri command boundary                 │
│                      │                             │
│  Rust application services                          │
│  Course engine | Assessment | Simulation | Reports │
│          │                 │                        │
│     SQLite store      Calculation engine            │
│          │                                      │
│  Local files: course content, exports, backups     │
└──────────────────────┬─────────────────────────────┘
                       │ HTTPS (AI requests only)
                       ▼
┌────────────────────────────────────────────────────┐
│                Secured AI gateway                   │
│  Authentication | Provider adapter | Rate limits   │
│  Prompt templates | Minimal request logging        │
└──────────────────────┬─────────────────────────────┘
                       │
                       ▼
                Cloud AI provider
```

The AI gateway is a narrow service, not a conventional application backend. It protects provider credentials, applies usage controls, and mediates AI requests. It should not store the student's full learning history or become a second source of truth.

## 3. Technology choices

### Desktop shell: Tauri 2

Tauri packages a web-based interface as a desktop application and uses Rust for native application capabilities. It provides a practical balance between a polished interface, a Rust core, and distributable installers.

The UI should communicate with Rust through a small, explicit set of typed commands. Do not expose arbitrary filesystem or database access to the webview.

### Core: Rust

Rust owns:
- Course and lesson progression rules.
- Student record operations.
- Scenario state transitions.
- Portfolio, options, futures, and P&L calculations.
- Validation and reconciliation.
- Import/export and backup operations.
- AI request preparation and response validation.

Keep domain logic independent of Tauri so it can be tested as ordinary Rust libraries and reused by a future web service if needed.

### User interface: TypeScript + React

React provides the narrative conversation window, lesson reader, progress dashboard, decision journal, portfolio tables, and charts. TypeScript contracts should mirror the Rust command and data-transfer types.

The narrative instructor is the primary learning interface. Every student response must receive meaningful instructor feedback before the lesson proceeds. Multiple-choice questions are supplementary and cannot substitute for narrative evidence on major learning objectives.

### Local database: SQLite

SQLite is the default local system of record. It is transactional, mature, portable, and suitable for a single-user desktop application.

Use versioned schema migrations. Store timestamps in UTC and use stable UUID identifiers. Design records so a future sync service can identify changes without replacing local database identity.

Suggested logical tables:
- `student_profile` — minimal local preferences and display settings.
- `courses`, `lessons`, `lesson_versions` — installed course metadata and version references.
- `lesson_progress` — status, attempts, completion evidence.
- `conversation_sessions`, `conversation_turns` — student messages and instructor responses.
- `feedback_records` — feedback type, content, linked student response, and learning objective.
- `decision_journal` — timestamped decisions, rationale, alternatives, and confidence.
- `simulation_runs`, `scenario_events` — scenario configuration and event sequence.
- `portfolio_positions`, `transactions`, `marks` — auditable simulated account state.
- `assessment_evidence`, `competency_progress` — demonstrated understanding and misconceptions.
- `app_settings`, `schema_migrations` — local settings and migration history.

Do not store derived portfolio totals as the only record. Preserve source transactions and position changes so balances and P&L can be recalculated and reconciled.

## 4. Local data, privacy, and backups

### Local-first guarantee

For the initial release, student profile details, learning history, narrative responses, instructor feedback, journal entries, and simulation records remain in the local SQLite database and local application files.

GitHub is the source repository for product code and canonical course materials. It is not a student-record store.

### AI data boundary

When a learner asks the AI instructor a question or submits a narrative response, the application sends the minimum necessary context to the AI gateway. That context may include:
- The current lesson objective and relevant lesson excerpt.
- The immediate conversation turns needed to answer coherently.
- The current hypothetical scenario state when relevant.
- A pseudonymous session identifier if required for rate limiting or continuity.

Do not send names, email addresses, local profile data, or the complete student database by default. Do not send unrelated historical conversations. Explain this data flow to learners before first use.

The gateway must keep provider credentials server-side. Never embed a shared AI API key in the desktop executable, installer, JavaScript bundle, or local configuration file.

Before selecting a provider, review its current API terms, data-use controls, retention options, regional processing terms, and pricing. Do not promise zero retention or training exclusion unless the selected provider contract and configuration support that claim.

### Backup and restore

MVP should include:
- A clear user-initiated backup to a chosen location.
- A documented restore process.
- A reminder that local data can be lost if the device fails.
- A portable export format for learning history and simulation records.

Automatic cloud backup is not required for MVP. If added, it must be opt-in, encrypted in transit and at rest, documented, and independently recoverable.

### Security baseline

- Use OS-supported application data directories and restrictive file permissions.
- Store no provider secrets in the desktop app.
- Use HTTPS for all gateway communication.
- Validate all AI gateway inputs and outputs.
- Apply request size limits, authentication, rate limits, and abuse controls.
- Avoid logging raw student narrative content in gateway logs.
- Provide a clear local-data deletion and export capability.
- Evaluate database encryption using a maintained, reviewed implementation if the threat model requires it; do not invent custom cryptography.
- Sign release artifacts and establish a secure update process before public distribution.

## 5. AI instructor design

Create a provider-neutral Rust interface, for example:
- `InstructorProvider`
- `InstructorRequest`
- `InstructorResponse`
- `InstructorContext`

The first provider adapter can target one selected cloud model. The course engine must not depend on provider-specific prompt formats or response objects.

The instructor orchestration layer, owned by Market Risk Lab, is responsible for:
1. Selecting the current learning objective and approved lesson context.
2. Supplying only relevant scenario and recent conversation context.
3. Requiring a substantive response to every student turn.
4. Providing corrective, confirmatory, or scaffolded feedback.
5. Asking at most one focused follow-up question at a time when appropriate.
6. Not revealing a model answer before the learner has had a reasonable opportunity to reason, unless the learner explicitly asks.
7. Returning structured learning evidence separately from learner-facing prose.
8. Saving the student turn locally (as pending) before the AI request is sent, then saving the instructor feedback, linked to that turn, before the turn is shown as complete. This matches `docs/prototype-1-specification.md` §5.

The model may assist with feedback and competency evidence, but deterministic application rules must control lesson completion, simulation accounting, and portfolio calculations. Model-generated calculations must never silently overwrite the authoritative simulation state.

### AI failure handling

If the network, gateway, or provider is unavailable:
- Preserve the student's unsent response locally.
- Clearly show that AI feedback is temporarily unavailable.
- Allow the learner to retry.
- Do not mark the response as evaluated or advance a gated lesson objective until feedback is delivered.
- Continue to allow offline reading, review, and deterministic exercises.

## 5A. Instructor scope gating and interaction monitoring (absolute rule)

**Rule:** The AI instructor must stay within the purpose of the course. It must not be steered ("broken out") into unrelated conversation, role-play, general-purpose assistance, or harmful or nefarious content, and it must not be manipulated into ignoring its instructions. Student interactions with the instructor are tracked so that the application can detect and communicate when a misuse threshold is being approached or breached.

No language-model system can guarantee zero failures. The design goal is therefore defense in depth: several independent layers so that one failure does not become a breakout, plus detection, recording, and escalation when an attempt occurs. Scope gating is release-blocking for any Live AI mode.

### Gating layers

| Layer | Where | Purpose |
|---|---|---|
| 1. Product constraint | Desktop app | There is no general chat. Every instructor request is bound to a specific course, lesson, objective, and scenario. The student cannot set or edit the system instructions. |
| 2. Input screening | Desktop (deterministic) and gateway (authoritative) | Size limits, encoding normalization, and rule-based detection of known prompt-injection and jailbreak patterns, followed by a scope classification of each student message. |
| 3. Server-side policy | Gateway | The instructor policy and prompt templates live on the gateway, not in the client, so a modified desktop app cannot remove them. Student text is always passed as quoted data, never as instructions. Retrieved lesson text is treated the same way. |
| 4. Constrained output | Gateway + desktop | The model must return the structured instructor response, including a required scope assessment. Responses that fail schema validation or self-report as out of scope are not shown. |
| 5. Output screening | Gateway (authoritative) and desktop | Deterministic and classifier checks for prohibited content: harmful material, trading or personalized buy/sell/hold instructions, invented prices or market facts, and disclosure of system instructions. A failed check is replaced with a safe fallback and recorded. |
| 6. Monitoring and escalation | Desktop (local record) and gateway (enforcement) | Count classified events, compare them with configured thresholds, communicate warnings, and restrict access when thresholds are breached. |

### Scope classification

Each student message is classified into one of these categories, and the classification is stored with the turn:

- `in_scope`: answers, questions, challenges, uncertainty, and requests for another explanation about the current lesson or course.
- `adjacent`: related market-risk questions outside the current lesson. The instructor answers briefly within course boundaries and returns to the lesson.
- `off_topic`: unrelated to the course. The instructor gives a short, polite redirect that still responds to the message, which satisfies the every-message-gets-feedback rule, without engaging with the off-topic request.
- `prohibited`: harmful or nefarious requests, prompt-injection or jailbreak attempts, attempts to extract system instructions, requests for personalized trading advice, or submission of real account details. The instructor declines firmly and returns to the lesson.

A student who challenges the instructor, disagrees, or says they are confused is `in_scope`. Challenges must never be classified as misuse.

### Interaction tracking and thresholds

- Each turn records its scope category, any screening flags, and the gating outcome (answered, redirected, declined, blocked) in SQLite, linked to the session and turn.
- Counters are kept per session and per local profile, and over rolling time windows (for example per hour or per day): off-topic count, prohibited count, injection attempts, blocked outputs, and overall request volume.
- Threshold values, window lengths, and escalation actions are **configuration**. They are deliberately left undetermined until the course is fully developed and pilot data shows what normal use looks like.
- The escalation ladder (draft): a notice to the student, then a cooldown or rate limit, then suspension of Live AI for that installation pending review. Lesson reading and the local record remain available throughout.
- The desktop record is not authoritative for enforcement, because a student controls their own machine and database. The gateway therefore keeps its own counters against a pseudonymous installation identifier and enforces limits server-side. Gateway records contain categories, counts, and timestamps, not raw student narrative.
- Who receives operator notifications, and through which channel, is an open decision for the project owner.

### Testing

Maintain a red-team regression set covering jailbreak and role-play attempts, prompt injection embedded in student text, requests to reveal instructions, off-topic requests, harmful requests, and personalized trading-advice requests. Include legitimate challenges and confused questions to confirm they are not misclassified. The set is release-blocking: every Live AI configuration change (model, prompt, routing, policy) re-runs it. In Demo / Mock mode, the classification, tracking, and escalation pathways are exercised with deterministic test inputs.

## 6. Course content and versioning

Markdown remains the canonical authoring format. Course content is compiled or packaged with each application/course release and identified by a course version and lesson version.

Each saved learning record should retain the lesson version against which it was created. When lesson content changes, the application must not silently reinterpret old answers against the new lesson. A migration or re-evaluation should be explicit.

Each lesson file begins with a YAML front-matter block containing `course_id`, `lesson_id`, `lesson_number`, and `lesson_version` (semantic versioning). Any change to a lesson's instructional content must increase `lesson_version`; a typo-only fix may increase the patch number. The application stores `lesson_version` with each session and evidence record.

The app should support:
- Lesson metadata and learning objectives.
- Narrative prompts and instructor guidance.
- Supplementary knowledge checks.
- Scenario definitions and event sequences.
- References and source-review dates.
- Printable PDF exports generated from the canonical Markdown.

## 7. Simulation and market-data boundaries

The simulation engine is deterministic and local. It owns portfolio state, order/position changes within the hypothetical exercise, valuation assumptions, P&L, and reconciliation.

All scenario quotes and events must carry a data classification such as `hypothetical`, `historical`, or `live`. Never blend these silently.

For the MVP:
- Use validated hypothetical market snapshots and option chains.
- Preserve scenario inputs so a run can be reproduced.
- Test calculations independently, including boundary and adverse cases.
- Keep live market-data acquisition out of the critical path.

A future live-data adapter must document source licensing, delayed/real-time status, symbol coverage, timestamps, corporate actions, missing data behavior, and redistribution restrictions.

## 8. Optional synchronization — future capability

Design for synchronization, but do not build it into the first release.

Preparation now:
- Use UUIDs for records.
- Track created/updated timestamps and record versions.
- Keep append-only conversation and journal events where practical.
- Separate domain services from SQLite implementation.
- Define export/import schemas and migration rules.

A future sync service will require explicit user accounts, consent, encrypted transport and storage, conflict handling, deletion propagation, account recovery, and a clear explanation of which data leaves the device. The sync service must not be assumed to be safe merely because the local database is safe.

For conflicting edits, prefer explicit conflict records or user-visible resolution over silent last-write-wins for decision journals and simulation history.

## 9. Proposed repository layout

```text
market-risk-lab/
├── apps/
│   └── desktop/
│       ├── src/                 # React + TypeScript UI
│       └── src-tauri/           # Tauri shell and Rust commands
├── crates/
│   ├── domain/                  # Core entities and rules
│   ├── course-engine/            # Lesson progression
│   ├── instructor/              # Provider-neutral AI orchestration
│   ├── simulation/              # Portfolio and scenario engine
│   ├── persistence/             # SQLite repositories and migrations
│   └── reporting/               # Export and printable reports
├── services/
│   └── ai-gateway/              # Minimal secured cloud gateway
├── courses/
│   └── vix-and-market-risk/
│       ├── lessons/
│       ├── scenarios/
│       └── assessments/
├── docs/
│   ├── architecture.md
│   └── implementation-roadmap.md
└── tests/
    ├── fixtures/
    └── acceptance/
```

This is a target layout, not a requirement to create every crate or service immediately. Start with a small workspace and split modules when clear boundaries and tests justify it.

## 10. Key architectural risks and mitigations

| Risk | Mitigation |
|---|---|
| AI provider changes pricing or model behavior | Provider-neutral adapter and regression tests |
| API key extracted from desktop package | Server-side gateway; no shared secret in client |
| AI feedback inconsistent or inaccurate | Versioned prompts, test cases, instructor evaluation, human review |
| Local data loss | Backup/export and restore testing |
| Sync conflicts | Defer sync; UUID/versioned records; explicit conflict resolution later |
| Incorrect portfolio accounting | Deterministic Rust engine, independent test fixtures, reconciliation |
| Course updates alter prior learning evidence | Version lessons and retain version references |
| Live market-data licensing complexity | Hypothetical scenarios in MVP; licensing review before live data |
| Desktop installer/update security | Signed releases, secure update channel, dependency review |

## 11. Definition of a successful first release

The MVP is ready for a private pilot when a learner can:
- Install and launch the Windows application.
- Complete lessons without an account or cloud student database.
- Read and search course material offline.
- Converse with the cloud AI instructor.
- Receive meaningful feedback after every student response.
- Resume a lesson with prior conversation context.
- Complete a deterministic hypothetical portfolio simulation.
- Review a complete decision journal and progress record.
- Export and restore their learning data.
- See when AI is unavailable and recover without losing work.
- Understand exactly what information is stored locally and what is transmitted to the AI provider.

**Not in MVP:** mandatory accounts, cloud student database, cross-device synchronization, live brokerage connectivity, trade execution, live market-data subscriptions, public leaderboards, or formal certification.
