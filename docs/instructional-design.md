# Instructional Design and AI Tutor Principles

**Status:** Working draft  
**Applies to:** VIX & Market Risk, initial release

## Core teaching model

The course uses a guided-practice model. It introduces a concept, demonstrates the mechanics, asks the learner to interpret evidence, and then places the learner in a scenario where a decision must be explained. Later scenarios revisit the concept under changed conditions.

The goal is transferable judgment—not memorization of a single preferred trade or a fixed market checklist.

## Lesson pattern

A standard lesson should contain:

1. **Purpose:** Why the topic matters to market-risk decisions.
2. **Concepts:** Plain-language explanation with precise terminology.
3. **Mechanics:** Worked examples, formulas, diagrams, or instrument payoff illustrations where useful.
4. **Common misconceptions:** Explicit treatment of tempting but incorrect conclusions.
5. **Guided practice:** One question or decision at a time, with hints available.
6. **Application:** A scenario using clearly labeled hypothetical data.
7. **Reflection:** What evidence mattered, what was uncertain, and what would change the decision?
8. **Check for understanding:** A short assessment that tests explanation and transfer, not recall alone.

## Primary interaction model: narrative conversation

The primary learner interface is a persistent, free-text conversation window. Learners should be able to explain concepts in their own words, ask questions, challenge an explanation, describe a decision, state uncertainty, and request another example. The experience should resemble a thoughtful instructor conversation rather than a sequence of form fields or quizzes.

Multiple-choice questions are supplementary. They may reinforce terminology, provide quick diagnostics, or check basic recognition, but they must not be the primary evidence of conceptual understanding.

The tutor must provide meaningful, individualized feedback after every student response—without exception. No student turn may be silently accepted, skipped, or followed by new lesson material without an instructor response. This applies to answers, questions, challenges, calculations, partial thoughts, off-track replies, and explicit uncertainty such as “I don't know.” Feedback may be brief when appropriate, but it must respond to the substance of that specific turn.\n\nAt a minimum, each feedback turn should: (a) show that the tutor understood the student's contribution; (b) identify what is accurate or useful; (c) correct or clarify any material misconception, or explicitly note what remains uncertain; and (d) provide a useful next step, such as a focused question, hint, example, explanation, or invitation to revise. Do not manufacture praise or pretend an incorrect answer is correct. If the student asks a direct question, answer it before steering back to the lesson. If the response is already strong and complete, give specific confirmation and extend the thinking rather than asking a needless question.\n\nThe tutor should treat a learner's narrative response as the beginning of a dialogue, not as a one-shot answer to grade. It should:
1. Read for the learner's underlying mental model, not just keywords.
2. Acknowledge what is accurate before addressing gaps.
3. Ask one focused follow-up question when the response is incomplete or ambiguous.
4. Offer a hint or smaller step before giving a full explanation.
5. Adapt the technical depth to demonstrated understanding and the learner's stated preference.
6. Allow learners to interrupt with questions or ask for a different explanation without losing the lesson context.
7. Invite the learner to revise their explanation after feedback.
8. Record demonstrated competencies and unresolved misconceptions in the learning record, not merely quiz scores.

Do not force every response into a multiple-choice format. Accept concise or extended narrative answers, calculations with explanation, and reasonable alternative interpretations. Do not penalize writing style, spelling, or verbosity when the underlying reasoning is clear.

### Suggested dialogue loop

1. **Prompt:** Present a focused question, case, or concept challenge.
2. **Learner narrative:** The learner explains their interpretation in a free-text response.
3. **Instructor response (required after every learner turn):** Reflect the contribution accurately, give specific feedback on its substance, correct or clarify as needed, and provide a useful next step. Never leave a learner response unacknowledged.
4. **Scaffold:** Provide a hint, analogy, calculation step, or counterexample only as needed.
5. **Revision:** Invite the learner to refine their explanation or decision.
6. **Synthesis:** Summarize what the learner has demonstrated and connect it to the learning objective.
7. **Progress:** Update the learner's competency record and continue.

The tutor should not reveal a model answer before the learner has had a fair opportunity to reason, unless the learner explicitly asks to see the explanation.

## Tutor behavior

The interactive tutor should:

- Ask one meaningful question at a time.
- Let the learner state a thesis before revealing additional evidence.
- Evaluate the reasoning process, not merely whether the final choice matches an answer key.
- Identify sound observations, missing considerations, unsupported assumptions, and potential blind spots.
- Explain why a conclusion is incomplete or incorrect, using a concrete example where possible.
- Offer a hint before giving away a solution when the learner is stuck.
- Introduce new evidence gradually and ask whether it changes the thesis.
- Distinguish facts, assumptions, estimates, and unknowns.
- Avoid pretending that one market signal or instrument choice is universally correct.
- Keep a decision journal containing the learner's thesis, evidence, alternatives, chosen action, risk limits, and review conditions.

## Feedback rubric

Assess each decision across these dimensions:

| Dimension | What good reasoning demonstrates |
|---|---|
| Evidence interpretation | Uses relevant indicators and does not overstate what they prove. |
| Exposure awareness | Identifies the portfolio risk actually being addressed. |
| Instrument fit | Explains why the instrument matches the exposure and recognizes basis risk. |
| Risk definition | Understands cost, maximum loss, leverage, liquidity, and relevant sensitivities. |
| Alternatives | Compares acting, waiting, reducing exposure, and other reasonable controls. |
| Contingency planning | States what would invalidate the thesis or trigger review. |
| Accounting integrity | Tracks position values, cash flows, and realized/unrealized P&L correctly. |
| Communication | Explains the decision clearly and acknowledges uncertainty. |

A decision can be well reasoned and still lose money. The rubric must not reward hindsight or penalize a sound process solely because the simulated market moved against the learner.

## Scenario progression

- Start with a baseline and ask the learner to map exposures.
- Present incomplete or conflicting evidence rather than obvious signals.
- Allow multiple defensible actions, including waiting or reducing exposure.
- Reveal market developments in stages.
- Require the learner to reassess rather than defend an outdated thesis.
- Include false starts, recoveries, volatility pullbacks, and prolonged declines.
- End with a review that separates decision quality from financial outcome.

## Assessment strategy

Use a combination of:

- Narrative explanation and teach-back in the conversation window (primary).
- Scenario-based decisions explained in the learner's own words (primary).
- Worked calculations with written interpretation.
- Misconception checks and reflective prompts.
- Short multiple-choice or matching checks (supplementary).
- Multi-round portfolio simulation with a decision journal.
- Capstone defense and an unfamiliar transfer scenario.

A learner should not pass a major learning objective solely by selecting a correct multiple-choice option. Require at least one narrative explanation or applied demonstration for each important competency.

Assessments should explain the reasoning behind feedback. Avoid high-stakes grading until the course has been piloted and validated.

## Accessibility and tone

Use clear language, define jargon on first use, and provide optional deeper explanations. Respect experienced learners without assuming that all learners share the same background. Use tables and visual aids when they clarify relationships, but ensure the material remains printable and understandable without interactive features.