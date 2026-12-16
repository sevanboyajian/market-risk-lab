# AI Instructor: Model Selection, Routing, Reliability, and Cost Controls

**Status:** Design proposal  
**Last reviewed:** 2026-12-16  
**Applies to:** Market Risk Lab desktop application and VIX & Market Risk course

## 1. Purpose and guiding principle

Market Risk Lab should provide one coherent AI instructor that students can question, challenge, and interact with throughout a lesson, practice exercise, or review assessment. The instructor should feel like a responsive teaching partner, not a sequence of multiple-choice tests.

The central design principle is:

> **Instructional reliability is more important than minimizing model cost or maximizing model sophistication.**

A confident but incorrect explanation, a faulty options calculation, or an internally inconsistent portfolio result can undermine the course. A more expensive model may improve reasoning on some tasks, but model selection alone does not make an answer correct. Reliability must be designed into the application through authoritative course material, deterministic calculations, validation, testing, transparency, and a willingness to say when the system is uncertain.

The student's ability to ask a question or raise a concern at any point is a core product requirement. The AI must respond meaningfully to every student contribution, including questions, objections, partial answers, uncertainty, and corrections.

## 2. The interactive-chat proof of concept

The VIX learning experience that informed this project was developed interactively through ChatGPT conversations using a free ChatGPT account. The learner could ask questions in their own words, challenge explanations, explore alternatives, and work through evolving portfolio scenarios.

This is an important product insight: a useful course does not need to be built around expensive models, elaborate agent frameworks, or multiple-choice testing. The essential learning experience is a student being able to engage in a natural dialogue and receive relevant feedback.

Market Risk Lab should preserve that experience:

- Students may ask questions at any point in a lesson.
- Students may challenge an explanation or point out a possible error.
- Students may explain their reasoning in narrative form.
- Students receive meaningful feedback after every response.
- The instructor should adapt its explanation to the student's actual concern.
- Multiple-choice questions may supplement instruction, but should not replace narrative evidence of understanding.

**Important billing distinction:** the successful ChatGPT free-account experience is evidence for the instructional interaction model. It does not mean that a separately deployed desktop application can use ChatGPT subscription access or API calls for free. A production application using a hosted model API will normally have its own provider account and usage-based costs. Students should not need their own ChatGPT subscription or API key if Market Risk Lab provides the instructor.

## 3. Model selection: three capability tiers

Use an adaptive routing policy. The student sees one instructor; the application selects the model behind the scenes. Model IDs and routing rules must be configuration-driven so they can be changed without rebuilding the desktop application.

The following OpenAI model assignments are an initial candidate configuration, not a final vendor commitment. Validate them against Market Risk Lab's own test suite before production.

| Tier | Candidate model | Intended role |
|---|---|---|
| Tier 1 — Routine | `gpt-6-luna` | High-volume, bounded instructional interactions |
| Tier 2 — Analytical | `gpt-6.2-sol` | Everyday reasoning and multi-factor teaching |
| Tier 3 — Expert review | `gpt-6.3-astra` | Selective use for difficult reasoning and high-value evaluations |

### Tier 1 — Routine instructor

Use for:
- Ordinary feedback on student answers.
- Definitions and focused explanations.
- Basic VIX, futures, options, and terminology questions.
- Clarifying a student's uncertainty.
- Asking one focused follow-up question.
- Routine lesson and review interactions.

A simple question should not be escalated merely because the student says they do not understand. Often the best response is a clearer explanation, a worked example, or a hint.

### Tier 2 — Analytical instructor

Use for:
- Multi-factor market scenarios.
- Interactions among VIX, futures term structure, breadth, sectors, credit, and options.
- Complex hedge comparisons.
- Persistent or recurring conceptual misunderstandings.
- Student challenges that require reconsidering an earlier explanation.
- Portfolio reasoning involving several positions or competing objectives.

### Tier 3 — Expert review

Reserve for:
- Capstone evaluations.
- Complex portfolio decision defenses.
- Integrated simulations with several interacting risks.
- Ambiguous or contradictory reasoning that materially affects an assessment.
- Selective review of important competency evidence.

Tier 3 should not be the default. A model's published capability description is not proof that it is a better instructor. Its value must be established through comparative testing on representative course examples.

## 4. Initial model pricing reference

The following Standard API token prices were shown on the OpenAI API pricing page when this document was prepared. Prices are per one million tokens and may change. Confirm the live pricing page before deployment or budgeting.

| Candidate model | Input / 1M tokens | Output / 1M tokens | Cached input / 1M tokens |
|---|---:|---:|---:|
| GPT-6 Luna | $0.10 | $0.50 | $0.01 |
| GPT-6.2 Sol | $2.00 | $10.00 | $0.10 |
| GPT-6.3 Astra | $8.00 | $40.00 | $0.40 |

Official references:
- [OpenAI API model catalog](https://developers.openai.com/api/docs/models)
- [OpenAI model selection guide](https://developers.openai.com/api/docs/guides/model-selection)
- [OpenAI API pricing](https://developers.openai.com/api/docs/pricing)

### Illustrative cost comparison

Assume, only for planning purposes:
- 5,000 input tokens per interaction.
- 1,500 output tokens per interaction.
- Standard token pricing, with no caching discount.

| Tier | Approximate cost per interaction | Approximate cost per 100 interactions |
|---|---:|---:|
| Tier 1 — Luna | $0.00125 | $0.125 |
| Tier 2 — Sol | $0.02500 | $2.50 |
| Tier 3 — Astra | $0.10000 | $10.00 |

An illustrative distribution of 75% Tier 1, 20% Tier 2, and 5% Tier 3 produces an estimated blended API cost of approximately **$1.09 per 100 interactions** under these assumptions. This is not a forecast. Actual cost depends on prompt size, output length, reasoning tokens, caching, model version, processing tier, retries, and the nature of the student's interaction.

The model mix should be driven by demonstrated instructional quality and risk, not by a target percentage. Do not force a complex task into a cheaper model merely to meet a routing quota.

## 5. Routing policy

The router should consider the current lesson objective, exercise type, scenario state, response complexity, and whether the interaction is routine or consequential.

| Interaction | Initial route | Rationale |
|---|---|---|
| Student defines VIX with a minor omission | Tier 1 | Routine feedback |
| Student asks what contango means | Tier 1 | Focused explanation |
| Student confuses VIX spot and futures | Tier 1 initially | Correctable misconception |
| Student repeatedly misunderstands futures convergence | Tier 2 | Deeper diagnosis |
| Student compares SPY puts with a sector hedge | Tier 2 | Multi-factor analysis |
| Student challenges a potentially incorrect explanation | Tier 2 review | Reconsider the reasoning |
| Student defends a complex portfolio decision | Tier 3 | High-value evaluation |
| Student completes the capstone | Tier 3 | Integrated assessment |

### Routing safeguards

- Do not equate a long response with a difficult response.
- Do not equate student uncertainty with a need for the most expensive model.
- Permit one controlled escalation when the initial model cannot handle the task.
- Avoid automatically calling two or three models for every student response.
- A model reviewing another model can provide a useful second opinion, but is not an authoritative correctness check. Models can share failure modes.
- If an expert assessment cannot be completed, mark it as pending or unavailable. Do not silently downgrade it and label it an expert evaluation.

## 6. Reliability: the primary engineering requirement

The project should assume that every language model can make mistakes, including confident factual errors, faulty arithmetic, inconsistent assumptions, and explanations that sound plausible but do not follow from the scenario.

The project owner identified two occasions during the interactive VIX course when the assistant made errors that the learner caught. Those incidents are direct evidence that model output must be checked rather than trusted solely because it is fluent or persuasive.

Reliability must be implemented in layers.

### 6.1 Deterministic calculations belong in application code

The language model must not be the authoritative calculator for portfolio or instrument mechanics.

Implement and test calculations in Rust (or another deterministic, tested application component), including as applicable:
- Position quantities and contract multipliers.
- Option premium cost and proceeds.
- Intrinsic value and expiration payoff.
- Mark-to-market profit and loss.
- Portfolio exposure and hedge coverage.
- Scenario-driven portfolio valuation.
- Futures position accounting and settlement assumptions.
- Option Greeks when included in the simulation.
- Time, date, and expiration calculations.

The AI may explain the calculation and discuss its implications, but the application supplies the authoritative result. The model must not silently override it.

Every calculation should have:
- Explicit inputs and units.
- Documented formulas and assumptions.
- Defined treatment of signs, multipliers, and rounding.
- Boundary and edge-case tests.
- Reconciliation tests using independently calculated expected results.
- A clear distinction between market value, cash flow, realized P&L, and unrealized P&L.

For options, for example, the application must distinguish the quoted premium per share from the total contract cost and apply the correct contract multiplier. For a multi-position portfolio, it must distinguish the portfolio's loss from the combined portfolio-plus-hedge result.

### 6.2 Validate AI explanations against authoritative course material

- Maintain a reviewed source register for financial definitions, contract specifications, formulas, and market mechanics.
- Provide the model with the relevant approved lesson material or reference excerpt.
- Keep course content versioned.
- Do not let the model invent live prices, option chains, VIX futures values, or market events.
- Clearly label hypothetical scenario data.
- Require the model to identify assumptions when a question cannot be answered from the supplied facts.
- Where a material fact is uncertain or not in the approved source material, the instructor should say so and explain what would need to be checked.

### 6.3 Validate structured outputs and scenario consistency

The instructor should return a structured response containing fields such as:
- Student-facing feedback.
- What the student got right.
- What is incomplete or incorrect.
- Any factual or calculation claims made.
- Whether the answer relies on an assumption.
- Competency evidence suggested.
- A focused follow-up question, if appropriate.
- A flag indicating uncertainty or a need for review.

The application validates required fields and checks that any referenced calculation or scenario value matches the authoritative application state. The student sees natural dialogue, not an exposed machine-readable record.

### 6.4 Use independent verification selectively

For high-consequence explanations or complex capstone reasoning, the system may request a second review. Prefer deterministic validation, reference checks, and reproducible calculations wherever possible. A second AI opinion is an additional signal—not proof.

### 6.5 Make correction a first-class feature

Students must be able to say, in effect, "I think that is wrong; check the calculation." The instructor should:
1. Re-examine the disputed claim and its assumptions.
2. Re-run any relevant calculation through the authoritative application logic.
3. Acknowledge an error plainly when one is found.
4. Provide the corrected result and explain what changed.
5. Record material corrections for quality review.

Do not make the student argue repeatedly to get a genuine reconsideration. Do not defend an earlier answer merely for consistency.

## 7. Test and evaluation program

Before selecting production models, create a common test library and run each candidate model against the same cases.

Include:
1. Correct and well-explained student responses.
2. Correct conclusions reached through flawed reasoning.
3. Partially correct responses.
4. Incorrect responses.
5. Uncertainty and requests for hints.
6. Challenges to the instructor's prior explanation.
7. Off-topic responses.
8. Sophisticated answers that expose ambiguity in the lesson.
9. Questions requiring arithmetic or portfolio calculations.
10. Scenarios with missing, conflicting, or deliberately misleading inputs.

Score each model for:
- Financial and conceptual accuracy.
- Correct identification of the learner's actual reasoning.
- Quality and usefulness of feedback.
- Ability to correct misconceptions without teaching a new one.
- Appropriate uncertainty and refusal to invent facts.
- Consistency with the supplied scenario state.
- Adherence to the lesson objective.
- Appropriate follow-up behavior.
- Correct use of deterministic calculation results.

A model that is cheaper but repeatedly produces incorrect financial explanations should not be selected for that task. A model that is more capable but does not materially improve measured results may not justify its added cost.

Maintain regression tests for every confirmed instructor error. When a prompt, model, course lesson, or routing rule changes, rerun the relevant tests.

## 8. Cost controls

Cost controls should reduce waste without weakening instructional reliability.

1. **Context discipline:** retain the full student history locally; send only the current objective, relevant lesson excerpt, scenario state, recent turns, and a concise summary of older relevant discussion.
2. **Response budgets:** use shorter limits for routine feedback and larger limits for complex analysis or capstone evaluation. Do not truncate an explanation in a way that makes it misleading.
3. **Prompt caching:** keep stable instructions and reusable course context in a consistent prompt prefix where the API supports caching.
4. **Usage accounting:** record model, model version, input/output tokens, cached tokens, reasoning usage when available, latency, retries, escalation reason, and estimated cost.
5. **Budgets and alerts:** use a dedicated API project, provider spend alerts, application-level per-student and global budgets, and daily monitoring. A notification is not the same as a hard stop; understand the provider's enforcement behavior.
6. **Graceful limits:** if the budget or provider availability prevents an AI response, preserve the student's work and explain the temporary limitation. Never fabricate feedback or imply an expert review occurred when it did not.
7. **No student API keys:** the course operator manages the provider account and includes AI usage in the course offering. Students should not need a separate AI subscription or API key.

Suggested initial output budgets for testing (not fixed requirements):
- Routine feedback: up to 400 tokens.
- Focused explanation: up to 700 tokens.
- Analytical discussion: up to 1,200 tokens.
- Capstone evaluation: up to 2,000 tokens.

## 9. Proposed application architecture

The desktop application retains the authoritative student record and course state. The AI gateway protects provider credentials and mediates API access.

1. The student enters a narrative response or question in the desktop application.
2. Rust instructor orchestration builds a minimal context packet and identifies the task type.
3. The routing policy selects a model and reasoning configuration.
4. The secure gateway calls the selected provider model.
5. The application validates the response structure and reconciles any calculations or scenario references against deterministic application state.
6. The student receives feedback and, when appropriate, one focused follow-up question.
7. The student response, feedback, model/version, routing reason, and usage metadata are saved locally.

The AI model must not mutate authoritative portfolio state, execute trades, or replace deterministic course progression logic. Provider credentials must never be embedded in the desktop executable or browser bundle.

## 10. Initial pilot policy

| Area | Initial policy |
|---|---|
| Default interaction | Tier 1 |
| Complex multi-factor analysis | Tier 2 |
| Capstone and difficult decision defense | Tier 3 |
| Escalation | One controlled escalation maximum by default |
| Multi-model review | Selective, not routine |
| Calculation authority | Deterministic application code |
| Course knowledge | Versioned, reviewed material |
| Student interaction | Narrative-first, open questions throughout |
| Feedback | Required after every student contribution |
| Correction | Explicit re-check and acknowledgment |
| API credentials | Secure gateway only |
| Student history | Local database; minimal context sent to AI |
| Cost measurement | Per interaction, lesson, and student |
| Model selection | Based on measured quality and cost |

## 11. Implementation sequence

1. **Build the reliability foundation:** define calculation contracts, source register, scenario data structures, and the instructor response schema.
2. **Create the model test set:** use representative VIX lesson interactions, known misconceptions, disputed explanations, and calculation cases.
3. **Benchmark candidate models:** compare quality, latency, and cost on identical cases.
4. **Implement the model adapter and router:** keep model IDs and routing policy configurable.
5. **Implement deterministic calculations and validation:** ensure the AI explains application-supplied results rather than inventing authoritative figures.
6. **Add usage controls and telemetry:** token accounting, budgets, alerts, retry policy, and graceful failure.
7. **Pilot with real learners:** review errors, learner challenges, model selection, and cost per completed course.

The first vertical slice remains intentionally small: launch the desktop application, open a lesson, submit a narrative response, receive useful feedback, ask a follow-up question or challenge the feedback, close the application, and resume the same conversation.

## 12. Decision summary

Market Risk Lab should use adaptive model routing, but it should not confuse model sophistication with correctness.

The product promise is:

**One accessible instructor that students can question at any time, backed by tested calculations, reviewed course knowledge, explicit uncertainty, and a transparent correction process.**

The initial three-tier OpenAI configuration is a hypothesis to test. The reliability architecture is a product requirement.
