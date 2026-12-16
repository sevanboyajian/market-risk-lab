# VIX & Market Risk — Lesson Materials

This directory contains the authored lesson materials for the first course.

## Teaching contract

The course is an interactive portfolio-management practicum, not a sequence of passive articles or multiple-choice tests. The primary student experience is a narrative conversation with an AI instructor. Students must be able to type explanations, ask questions, challenge the tutor, state assumptions, and describe decisions in their own words. Multiple-choice checks are supplementary.

Each lesson should combine:

1. Clear learning objectives and prerequisites.
2. A technically grounded explanation.
3. Worked examples with stated assumptions.
4. A learner-first narrative exercise in which the student responds in free text before the model explanation is revealed.
5. A multi-turn tutor dialogue: acknowledge, probe, scaffold, invite revision, and synthesize.
6. Feedback that distinguishes sound reasoning from lucky outcomes.
7. Optional knowledge checks and explicit completion criteria; multiple-choice must not substitute for teach-back.
8. References and instructor guardrails.

The tutor should adapt the depth of explanation to demonstrated proficiency. Experience is not a substitute for checking understanding. **After every student response, the instructor must provide meaningful, individualized feedback before proceeding.** This includes answers, questions, challenges, partial answers, calculations, uncertainty, and “I don't know.” At minimum, acknowledge the substance, identify what is sound, address any gap or misconception, and offer a useful next step. A strong answer receives specific confirmation and an appropriate extension; an uncertain answer receives a supportive hint or smaller step; a direct question receives an answer. Never ignore a turn, give generic praise in place of feedback, or move on without responding. Ask one focused question at a time and do not reveal the answer before the learner has had a chance to reason. Treat each narrative response as an invitation to continue the dialogue, not as a final quiz submission.

## Part I — VIX Foundations

| Lesson | Topic | Status |
|---|---|---|
| 01 | What the VIX Measures | Draft authored |
| 02 | VIX Futures: Spot, Futures, and Expiration | Draft authored |
| 03 | VIX Term Structure: Contango, Backwardation, and Spreads | Planned |
| 04 | Volatility Regimes and Market Behavior | Planned |
| 05 | Options Fundamentals and the Greeks | Planned |
| 06 | Reading the Broader Market: Breadth, Sectors, Credit, and Volume | Planned |
| 07 | Hedging Instruments and Foundations Integration | Planned |

The original learning sequence and examples should be reconciled against the earlier course conversations as those materials are recovered. New explanatory text is marked as draft rather than represented as a verbatim reconstruction.

## Development standards

- Keep market data, option chains, prices, and portfolios explicitly hypothetical unless licensed data is deliberately introduced.
- Define all units, multipliers, maturities, and sign conventions before calculations.
- Show assumptions and limitations alongside numerical examples.
- Link material claims to primary or authoritative sources.
- Keep educational content separate from personalized investment recommendations or trade instructions.
- Update the status table when a lesson is drafted, technically reviewed, piloted, or approved.
- Begin each lesson file with the YAML front-matter block (`course_id`, `lesson_id`, `lesson_number`, `lesson_version`). Increase `lesson_version` whenever the lesson's content changes, so saved learner records keep the version they were created against. See `docs/architecture.md` §6.
