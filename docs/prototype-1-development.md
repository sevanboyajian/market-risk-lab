# Prototype 1 — Development, Run, and Test Guide

**Status:** Prototype 1 in progress. Demo / Mock instructor, plus a Live AI mode through the gateway (built and tested locally; not yet tested against the real model)
**Applies to:** `apps/desktop`, `crates/mrl-core`, and `services/ai-gateway`

## What is built

| Area | State |
|---|---|
| Tauri 2 desktop shell (Windows target) | Implemented |
| Lesson 1 rendered from the canonical Markdown file | Implemented |
| Persistent free-text conversation in SQLite | Implemented and tested |
| Save-before-request, pending/failed/retry, no duplicate on retry | Implemented and tested |
| Recovery of a request interrupted by closing the app | Implemented and tested |
| Scope classification and gating outcome stored per turn | Implemented (local, deterministic layer only) |
| Demo / Mock instructor (scripted, clearly labeled, not AI) | Implemented |
| Secured AI gateway (Cloudflare Worker, Claude Haiku 5.5) | Implemented and tested with a fake model and its local mock. **Not yet deployed**; needs the owner's Cloudflare and Anthropic accounts (`services/ai-gateway/README.md`) |
| Live AI mode in the desktop app (connect, switch, token in Credential Manager) | Implemented and tested end to end against the local gateway mock, including close and relaunch |
| Gateway-side gating layers 1–6 | Implemented; counters recorded, **misuse thresholds not set** |
| Instructor and red-team test sets against the real model | **Not run.** Release-blocking before students use Live AI; costs a small amount of API spend |

## Repository layout

```text
Cargo.toml                    Rust workspace (release profile lives here)
crates/mrl-core/              Domain logic, independent of Tauri
  migrations/0001_initial.sql SQLite schema (versioned migration)
  migrations/0002_app_settings.sql  Non-secret settings (gateway URL, mode)
  src/lesson.rs               Lesson front matter + guided-practice extraction
  src/store.rs                SQLite store: sessions, ordered turns, transactions
  src/service.rs              Conversation workflow (save -> request -> save)
  src/instructor.rs           Provider-neutral instructor interface
  src/demo.rs                 Demo / Mock instructor (scripted, not AI)
  src/gateway.rs              Live provider: HTTPS client for the AI gateway
  src/gating.rs               Input validation, scope classification, escalation
  tests/persistence.rs        Integration tests against real SQLite files
apps/desktop/                 React + TypeScript UI (Vite)
  src/App.tsx                 Lesson reader + conversation
  src/api.ts                  Typed wrappers for the Tauri commands
  src/App.test.tsx            UI tests for narrative and failure states
  src-tauri/src/lib.rs        Tauri commands (the only UI-to-native boundary)
  src-tauri/src/credentials.rs  Gateway token in the OS credential store
services/ai-gateway/          Cloudflare Worker: provider key, policy, gating
scripts/e2e/                  Desktop-to-gateway end-to-end check (Linux)
```

### Deviation from the target architecture

`docs/architecture.md` §9 lists separate `domain`, `course-engine`, `instructor`, and `persistence` crates. Prototype 1 uses **one** core crate (`mrl-core`) with those concerns as modules, because the prototype is small and the boundaries are not yet proven. The modules can be split into crates later without changing behaviour. The gateway client is behind the `gateway` cargo feature so the core stays usable without an HTTP stack.

### Command boundary

The webview can call only these commands: `app_info`, `get_lesson`, `open_session`, `submit_turn`, `request_feedback`, `set_simulate_failure` (demo control), `connect_live`, `set_instructor_mode`, and `disconnect_live`. The gateway token passes from the UI to native code once, in `connect_live`, and is never returned to the webview. The Tauri capability grants only `core:default`; no filesystem, shell, HTTP, or SQL plugin is exposed to the UI.

## Windows prerequisites

- Visual Studio Build Tools with the "Desktop development with C++" workload (MSVC) and a Windows SDK
- Microsoft Edge WebView2 Runtime (included with Windows 11)
- Rust (stable, `x86_64-pc-windows-msvc` toolchain) via rustup
- Node.js LTS or newer, with npm
- Git

Clone outside OneDrive, for example `C:\dev\market-risk-lab`, so file syncing does not interfere with builds.

## Commands

Run from `apps\desktop` unless noted.

| Purpose | Command |
|---|---|
| Install JavaScript dependencies | `npm ci` |
| Run the app in development mode | `npm run tauri dev` |
| UI tests | `npm test` |
| TypeScript type check | `npm run typecheck` |
| TypeScript lint | `npm run lint` |
| Build the Windows installer | `npm run tauri build` |
| Rust tests (from repository root) | `cargo test --workspace` |
| Rust lint (from repository root) | `cargo clippy --workspace --all-targets -- -D warnings` |
| Rust formatting check (from repository root) | `cargo fmt --all --check` |

The first Rust build downloads and compiles dependencies and can take several minutes.

`npm run tauri build` produces an NSIS installer under `target\release\bundle\nsis\` at the repository root. The installer is **unsigned** in Prototype 1, so Windows SmartScreen may warn; choose "More info" then "Run anyway". Code signing is a release task (roadmap Phase 6).

## Where local data lives

The SQLite database is `market-risk-lab.sqlite3` in the app data folder for the identifier `org.marketrisklab.desktop`. On Windows this is `%APPDATA%\org.marketrisklab.desktop\`. The full path is shown in the app under **Demo controls**. Never commit this file; it contains student text.

To start completely fresh, close the app and delete that folder.

## Persistence rules implemented

1. A student message is validated, classified, and saved as `pending` before any instructor request.
2. Instructor feedback is saved and the student turn marked `evaluated` in a single transaction.
3. A failed request marks the turn `failed` with a reason; the message remains and **Retry** reuses the same turn.
4. A new message cannot be sent while an earlier one is waiting for feedback, so turns cannot be skipped or reordered.
5. On launch, any turn left `pending` by a closed app is marked `failed (interrupted)` and offered for retry.
6. Each session stores course and lesson identifiers and the lesson version from the lesson's front matter.
7. On launch, the most recent active Lesson 1 session is restored; a new one is created only if none exists.

## Demo / Mock instructor

The demo instructor is deterministic code, not a language model. It recognises a fixed set of Lesson 1 ideas (direction claims, option-price reasoning, uncertainty, challenges, direct questions, off-topic and prohibited requests) and assembles feedback from lesson-grounded text. It always quotes the student's message so the response is visibly tied to it. It is labeled "Demo / Mock instructor: scripted responses, not AI" in the header and on every instructor turn, and stored with `instructor_mode = 'demo'`.

It simulates 1.5 seconds of latency so the pending state is visible, and **Demo controls → Simulate instructor unavailable** makes every request fail, to test failure and retry.

## Live AI mode

The **Live AI instructor** panel (bottom of the conversation pane) takes the gateway address and an installation token issued by the course operator. Connecting checks both against the gateway's `/v1/status`, saves the token in the OS credential store (Windows Credential Manager), saves the address and chosen mode in SQLite, and switches new messages to the gateway. The mode and connection are restored at launch without a network call. **Use Demo instructor** switches back; **Disconnect this computer** removes the token.

Every instructor turn records its own mode, provider and model, so a session can contain both Demo and Live turns and each is labeled. If the gateway runs its local test mock, the header reads "Gateway test mode: scripted responses, not AI". A gateway or provider failure leaves the message saved as `failed` with the gateway's explanation and a **Retry** button.

Gateway setup and operation: `services/ai-gateway/README.md`.

## Scope gating in this prototype

`gating.rs` provides the local, deterministic screening layer from `docs/architecture.md` §5A: input normalization and size limit (8,000 characters), keyword-based classification into `in_scope`, `adjacent`, `off_topic`, or `prohibited`, and an escalation function. Misuse thresholds are unset, so no escalation occurs. This layer will miss some misuse and can misclassify; it is not the authoritative gate. In Live mode the gateway applies the authoritative layers (`services/ai-gateway/README.md`). The red-team test set against the real model is still required before students use Live AI.

## Known limitations

- Live AI has not yet been demonstrated against the real model; the real-AI acceptance criterion remains open until the gateway is deployed and tested.
- On Linux (development only) the token is kept in the kernel keyring, which does not survive a reboot.
- Single local profile and a single Lesson 1 session; there is no "start over" action yet.
- Unsigned installer.
- The keyword classifier is intentionally simple (see above).
