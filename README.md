# Market Risk Lab

**Understand. Evaluate. Decide.**

Market Risk Lab is an educational project focused on market risk, volatility, portfolio exposure, and disciplined risk-management decisions. Its first course is **VIX & Market Risk**.

The project is designed to teach learners how to interpret imperfect and sometimes conflicting evidence, compare risk-management choices, understand instrument mechanics, and explain decisions under uncertainty. It is not a signal service, automated trading system, or source of personalized investment recommendations.

## Project status

Early curriculum and product design. The curriculum map is a working draft, not an approved public course. It requires reconciliation against the original learning conversations, technical review, scenario validation, and a learner pilot before public release.

## Running Prototype 1

Prototype 1 is a Windows desktop app (Tauri 2, Rust, React) for the Lesson 1 learning journey. It has a clearly labeled **Demo / Mock instructor** (scripted, not AI) and a **Live AI** mode that talks to the course's secured AI gateway (`services/ai-gateway`, a Cloudflare Worker using Claude Haiku 5.5). See:

- `docs/prototype-1-development.md` — prerequisites, build/run/test commands, layout, and known limitations.
- `docs/prototype-1-hand-test-checklist.md` — step-by-step manual acceptance test.
- `services/ai-gateway/README.md` — gateway setup (accounts, deploy, tokens) and operation.

Quick start (Windows, from `apps\desktop`): `npm ci` then `npm run tauri dev`.

## Repository guide

- `docs/vision-and-scope.md` — product purpose, boundaries, and initial audience.
- `docs/instructional-design.md` — teaching approach, tutor behavior, and assessment philosophy.
- `docs/technical-standards.md` — accuracy, simulation, accounting, and safety requirements.
- `docs/architecture.md` — approved local-first desktop architecture and data boundaries.
- `docs/implementation-roadmap.md` — phased MVP delivery plan and acceptance criteria.
- `docs/prototype-1-specification.md` — the first end-to-end desktop prototype scope and acceptance tests.
- `docs/interactive-market-indicators-lab-spec.md` — scope and acceptance criteria for the standalone historical charting lab.
- `docs/market-indicators-data-contract.md` — normalized market-data schemas and replay integrity rules.
- `apps/market-indicators-lab/` — standalone browser dashboard prototype; see its README for local launch instructions.
- `CLAUDE.md` — project instructions and non-negotiable implementation rules for Claude Code.
- `docs/ai-instructor-model-strategy.md` — adaptive model selection, routing, reliability safeguards, and cost controls.
- `courses/vix-and-market-risk/curriculum-map-v0.2.md` — detailed working curriculum map.
- `CHANGELOG.md` — material project and curriculum changes.

## Working principles

1. Keep course content independent of the delivery application.
2. Use Markdown as the canonical authoring format; generate PDFs as release snapshots.
3. Label simulated prices, option chains, portfolios, and market events as hypothetical.
4. Teach decision quality and trade-offs, not hindsight-based answers.
5. Preserve a traceable source register and review material technical claims before release.
6. Do not present course examples as individualized financial advice.

## Initial learning product

The first course combines a beginner on-ramp with progressively more demanding market-risk analysis and a multi-round portfolio simulation. Topics include VIX construction and interpretation, VIX futures and term structure, options and Greeks, market breadth, sectors and credit, hedging instruments, portfolio exposure, hedge management, and integrated decision-making.

## Contributions and review

During the design phase, changes should be proposed through focused issues or pull requests. Technical corrections should include a source or a reproducible calculation. Scenario changes should include expected state transitions and validation checks.

## License

No license has been selected yet. Until a license is added, all rights are reserved by default; do not assume that repository visibility grants permission to reuse or redistribute course materials.