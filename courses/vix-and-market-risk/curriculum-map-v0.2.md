# VIX & Market Risk
## Detailed Curriculum Map — Interactive Portfolio Management Practicum

**Version:** 0.2  
**Date:** December 15, 2026  
**Status:** Expanded curriculum specification; pending source reconciliation and technical review

## 1. Purpose and design position

This map expands Blueprint v0.1 into a teachable sequence with lesson-level scope, measurable outcomes, prerequisites, learning activities, and assessments. It is designed for a public audience with a beginner on-ramp and intermediate/advanced depth.

**Core promise:** learners practice interpreting market evidence, evaluating risk, choosing among alternatives—including doing nothing—and managing a hypothetical portfolio as conditions evolve.

The course teaches decision quality, not trading signals or guaranteed outcomes. All initial simulations use explicitly hypothetical data and fictional portfolios.

## 2. Course structure at a glance

| Stage | Units | Primary capability |
|---|---:|---|
| Orientation | 0 | Establish baseline and decision discipline |
| Part I — Foundations | 1–7 | Understand VIX, futures, options, Greeks, market internals, and hedging choices |
| Part II — Advanced practicum | 8–13 | Size and manage risk across regimes and instruments |
| Part III — Capstone | 14–15 | Integrate skills in a stateful portfolio simulation and defend decisions |

**Suggested delivery:** self-paced modular course, approximately 25–35 hours of learner effort, plus optional extended simulation practice. Actual duration should be validated in a pilot.

## 3. Graduate-level learning outcomes

1. Explain what VIX measures, how it is derived at a high level, and what it cannot predict.
2. Distinguish spot VIX, VIX futures, VIX options, and volatility-linked exchange-traded products.
3. Interpret contango, backwardation, convergence, and calendar spreads using explicit sign conventions.
4. Combine price action, breadth, sector behavior, credit conditions, and volatility evidence.
5. Explain option contract mechanics, payoff, breakeven, and the practical meaning of the Greeks.
6. Estimate portfolio exposure and delta-equivalent sensitivity while explaining basis and model limitations.
7. Compare protective puts, put spreads, volatility instruments, equity reduction, and cash/T-bills.
8. Develop staged plans for entry, adjustment, monetization, rolling, exit, and re-entry.
9. Maintain accurate portfolio accounting, separating realized/unrealized P&L and returned capital from profit.
10. Defend decisions using evidence available at the time, including conflicting evidence and uncertainty.

## 4. Detailed unit and lesson map

### PART I — FOUNDATIONS

#### 0. Orientation & diagnostic

**Unit purpose:** Set expectations, establish baseline knowledge, and introduce disciplined decision-making.

**Lesson sequence / content:**
1. Course purpose, boundaries, and learning contract
2. Diagnostic: investing, volatility, options, probability, and portfolio concepts
3. How to read scenario data; facts vs assumptions vs interpretations
4. Decision journal: thesis, evidence, alternatives, invalidation, review point

**Measurable learning objectives:**
- Explain what the course does and does not provide.
- Identify personal knowledge gaps without treating experience as proficiency.
- Use a repeatable decision-journal format.

**Prerequisites:** None; introductory investing familiarity helpful.

**Learning activities and assessment:** Diagnostic; baseline market-snapshot interpretation; first decision journal entry.

#### 1. Market risk and the VIX

**Unit purpose:** Understand implied volatility and the VIX as a measure, not a directional signal.

**Lesson sequence / content:**
1. Price risk, volatility, realized vs implied volatility
2. S&P 500 options inputs and the VIX's approximate 30-day constant-maturity measure
3. Annualized volatility intuition; translating volatility into rough expected-move ranges
4. What VIX does not say: direction, timing, certainty, or an individual stock's volatility
5. VIX levels vs changes; spikes, persistence, and context

**Measurable learning objectives:**
- Explain what VIX measures and its limitations.
- Distinguish implied from realized volatility.
- Interpret a VIX reading without making a directional prediction.

**Prerequisites:** 0; basic stock-index familiarity.

**Learning activities and assessment:** Concept check; interpret three contrasting VIX/market snapshots.

#### 2. VIX futures and term structure

**Unit purpose:** Distinguish spot VIX from futures and interpret the curve with correct mechanics.

**Lesson sequence / content:**
1. Spot VIX vs VIX futures; contract expirations and settlement concepts
2. Contango, backwardation, curve slope, and calendar spreads
3. Near-month/second-month spread and sign convention
4. Convergence, risk premium, positioning, supply/demand, and uncertainty
5. Why futures are not a forecast of future spot VIX

**Measurable learning objectives:**
- Read a futures curve and calculate a maturity spread.
- Explain contango and backwardation without treating them as forecasts.
- Describe convergence and basis/roll considerations.

**Prerequisites:** 1.

**Learning activities and assessment:** Curve-reading worksheet; spread calculation; misconception check.

#### 3. Volatility regimes and market behavior

**Unit purpose:** Recognize different volatility environments and their implications for risk management.

**Lesson sequence / content:**
1. Quiet/low-volatility regimes and complacency risk
2. Volatility shock vs persistent stress vs volatility normalization
3. Volatility clustering and changing correlations
4. Event risk, gap risk, liquidity, and volatility risk premium
5. Regime transitions and confirmation rather than single-indicator reactions

**Measurable learning objectives:**
- Classify a hypothetical volatility regime using multiple observations.
- Distinguish a temporary shock from persistent deterioration.
- Identify what evidence would change the classification.

**Prerequisites:** 1–2.

**Learning activities and assessment:** Regime classification exercise; scenario update and written rationale.

#### 4. Options fundamentals and Greeks

**Unit purpose:** Understand option contracts, payoff mechanics, and the practical meaning of Greeks.

**Lesson sequence / content:**
1. Calls, puts, rights/obligations, contract multiplier, expiration
2. Strike, moneyness, intrinsic/extrinsic value, premium, bid/ask, liquidity
3. Expiration payoff and breakeven for long calls and puts
4. Delta, gamma, theta, vega, rho as sensitivities—not guarantees
5. How Greeks change with price, time, and implied volatility
6. Long vs short option risk; assignment/exercise and settlement overview

**Measurable learning objectives:**
- Read a basic option quote.
- Calculate contract premium and expiration breakeven.
- Explain each Greek in plain language and identify what it does not guarantee.

**Prerequisites:** 1; arithmetic and percentage fluency.

**Learning activities and assessment:** Payoff diagrams; premium/breakeven calculations; Greek interpretation quiz.

#### 5. Reading the broader market

**Unit purpose:** Build a multi-factor market diagnosis from price, breadth, sectors, credit, and volume.

**Lesson sequence / content:**
1. Index price action, trend, support/resistance as descriptive context
2. Advance/decline line, advancing/declining issues, new highs/lows, percent above moving averages
3. Sector performance and relative strength; technology and financials as examples
4. Credit spreads and risk appetite; liquidity and volume context
5. Intraday vs end-of-day evidence; breadth divergence and confirmation
6. Avoiding causal claims from correlation or relative performance

**Measurable learning objectives:**
- Combine price action with breadth, sector, and credit evidence.
- Identify confirming and conflicting signals.
- State confidence and uncertainty without overclaiming.

**Prerequisites:** 0–3.

**Learning activities and assessment:** Market dashboard interpretation; evidence matrix; diagnosis memo.

#### 6. Hedging instruments and protection choices

**Unit purpose:** Match an instrument or no-trade decision to the risk being addressed.

**Lesson sequence / content:**
1. Protective puts and put spreads: payoff, premium, cap/floor trade-offs
2. Index vs sector vs single-stock hedges; basis and concentration risk
3. VIX futures, VIX options, and volatility-linked funds: distinct mechanics and risks
4. Cash/T-bills and direct equity reduction as alternative risk controls
5. Instrument selection by objective, horizon, cost, liquidity, and maximum loss
6. Why a hedge is not the same as a short-term directional bet

**Measurable learning objectives:**
- Compare at least three risk-management alternatives.
- Explain instrument fit and key failure modes.
- Justify a no-trade or exposure-reduction decision when appropriate.

**Prerequisites:** 4–5.

**Learning activities and assessment:** Instrument-selection case; payoff comparison; written hedge thesis.

#### 7. Foundations integration lab

**Unit purpose:** Synthesize the foundational concepts into a coherent market-risk assessment.

**Lesson sequence / content:**
1. Integrated snapshot: index, VIX, futures curve, breadth, sectors, credit
2. Separate observation, interpretation, thesis, and action
3. Scenario branches: improving, deteriorating, and mixed evidence
4. Decision journal and review triggers

**Measurable learning objectives:**
- Produce a structured market diagnosis.
- Propose a defensible action with alternatives and invalidation conditions.
- Explain why multiple answers may be reasonable.

**Prerequisites:** 1–6.

**Learning activities and assessment:** Foundations checkpoint; oral/written case defense.

### PART II — ADVANCED PRACTICUM

#### 8. Portfolio exposure, hedge sizing, and basis risk

**Unit purpose:** Estimate exposure and hedge sensitivity while avoiding false precision.

**Lesson sequence / content:**
1. Portfolio weights, concentration, beta and benchmark mismatch
2. Delta-equivalent shares and notional sensitivity
3. Contract multiplier, contract count, premium budget, and hedge cost
4. Hedge ratios vs actual portfolio loss protection
5. Basis risk, changing delta, gamma, and imperfect correlation
6. Stress testing and sensitivity ranges

**Measurable learning objectives:**
- Calculate portfolio allocations and approximate exposure.
- Estimate delta-equivalent hedge sensitivity.
- Explain why a nominal 100% delta hedge is not guaranteed full protection.

**Prerequisites:** 4, 6–7.

**Learning activities and assessment:** Sizing worksheet; stress test; critique an overconfident hedge claim.

#### 9. Buying protection in low-volatility conditions

**Unit purpose:** Evaluate the economics and timing of protection before volatility expands.

**Lesson sequence / content:**
1. Volatility level vs option premium; implied volatility and skew
2. Expiration selection and time horizon
3. Strike selection, delta, cost, and payoff trade-offs
4. Event calendar, liquidity, and staged entry
5. Carry cost and the risk of buying protection too early

**Measurable learning objectives:**
- Compare hypothetical puts across strikes and expirations.
- Explain the cost of protection and what risk it covers.
- Create entry and review rules without claiming to time the market.

**Prerequisites:** 4, 8.

**Learning activities and assessment:** Option-chain comparison; protection budget decision.

#### 10. Prolonged declines and persistent stress

**Unit purpose:** Manage a portfolio through a grinding decline rather than a single shock.

**Lesson sequence / content:**
1. Breadth deterioration and sector participation
2. Near-term vs longer-dated protection
3. Roll, maintain, reduce, or replace a hedge
4. Cash deployment and liquidity reserves
5. Avoiding repeated reactive trades and excessive turnover

**Measurable learning objectives:**
- Distinguish shock response from persistent-risk management.
- Evaluate hedge maintenance as time and conditions change.
- Explain trade-offs among protection, cash, and exposure reduction.

**Prerequisites:** 2–3, 5–6, 8–9.

**Learning activities and assessment:** Multi-round decline simulation; hedge review journal.

#### 11. VIX futures and volatility strategy mechanics

**Unit purpose:** Understand futures-based exposure, calendar structures, and asymmetric risks.

**Lesson sequence / content:**
1. VIX futures P&L and margin/mark-to-market concepts
2. Long and short futures exposure; gap and leverage risk
3. Calendar spreads: spread definition, position signs, and P&L
4. Convergence thesis vs directional thesis
5. VIX-linked ETP structure, daily objectives, and compounding/roll effects
6. VIX options settlement reference and expiration mechanics

**Measurable learning objectives:**
- Calculate a simplified futures and calendar-spread P&L.
- State the position's actual risk thesis and sign convention.
- Distinguish futures, options, and ETP mechanics.

**Prerequisites:** 2, 4, 6.

**Learning activities and assessment:** Worked P&L lab; sign-convention validation; product-mechanics assessment.

#### 12. Sector, single-name, and crypto interactions

**Unit purpose:** Separate exposures and evaluate changing correlations across asset classes.

**Lesson sequence / content:**
1. Broad-market vs sector-specific protection
2. Concentration and idiosyncratic risk in a single stock
3. Relative strength, sector rotation, and limits of flow inference
4. Bitcoin/equity correlation as regime-dependent
5. Diversification, safe-haven claims, and sample-size caution
6. Matching hedge to exposure rather than headline narrative

**Measurable learning objectives:**
- Identify portfolio-specific and market-wide risks.
- Choose broad vs targeted risk controls and explain basis risk.
- Avoid treating short-term divergence as proof of safe-haven behavior.

**Prerequisites:** 5–8.

**Learning activities and assessment:** Cross-asset scenario; exposure map; correlation-misconception check.

#### 13. Hedge management, monetization, and re-entry

**Unit purpose:** Manage a hedge as a changing position with explicit review and exit criteria.

**Lesson sequence / content:**
1. Unrealized vs realized P&L; closing proceeds vs profit
2. Partial profit-taking and residual protection
3. Rolling expiration and strike; re-entry after volatility pullback
4. Hedge decay, delta changes, and changing portfolio exposure
5. Staged equity redeployment and cash management
6. Thesis invalidation, stop rules, and decision discipline

**Measurable learning objectives:**
- Reconcile hedge P&L correctly.
- Develop partial-exit and re-entry conditions.
- Explain why hedge profits and portfolio losses must be evaluated separately.

**Prerequisites:** 8–12.

**Learning activities and assessment:** Hedge lifecycle simulation; P&L reconciliation exercise.

### PART III — CAPSTONE

#### 14. Integrated portfolio risk simulation

**Unit purpose:** Manage a hypothetical portfolio through evolving market regimes and competing evidence.

**Lesson sequence / content:**
1. Starting portfolio and constraints; exposure and liquidity map
2. Round 1: early warning signs and mixed evidence
3. Round 2: breadth deterioration, sector stress, and curve changes
4. Round 3: selecting broad-market or targeted protection
5. Round 4: continued decline, hedge adjustment, and cash decisions
6. Round 5: volatility pullback, profit-taking, and recovery uncertainty
7. Round 6: staged re-entry, sector rotation, and renewed stress
8. Final portfolio reconciliation and decision review

**Measurable learning objectives:**
- Maintain accounting integrity across holdings, cash, options, and P&L.
- Make and revise decisions as new evidence arrives.
- Defend choices using information available at the time.
- Compare outcome with decision quality and stated risk limits.

**Prerequisites:** Completion of Parts I–II or instructor-approved diagnostic.

**Learning activities and assessment:** Multi-round simulation; decision journal; final portfolio report.

#### 15. Capstone defense and transfer

**Unit purpose:** Demonstrate independent judgment and transfer the framework to a new scenario.

**Lesson sequence / content:**
1. Present original thesis, evidence, conflicting signals, and alternatives
2. Explain instrument fit, sizing, cost, and maximum loss
3. Review decisions that worked and failed without hindsight bias
4. Apply framework to a new unpracticed market regime
5. Personal learning plan and next-step resources

**Measurable learning objectives:**
- Communicate a complete risk-management process.
- Identify limitations and uncertainty.
- Transfer the framework to a new hypothetical case.

**Prerequisites:** 14.

**Learning activities and assessment:** Capstone rubric; new-case assessment; learner reflection.

## 5. Capstone simulation specification

### Starting portfolio

| Holding | Hypothetical initial value |
|---|---:|
| S&P 500 ETF | $90,000 |
| Nvidia | $35,000 |
| Other technology stocks | $25,000 |
| Bitcoin | $20,000 |
| Short-term Treasury bills | $30,000 |
| **Total** | **$200,000** |

This portfolio is retained from the initial blueprint as a teaching baseline, not as a model portfolio or recommendation. In the student version, tickers, prices, and option chains must be clearly labeled hypothetical.

### Simulation rounds

1. Establish baseline exposure, concentration, liquidity, and risk budget.
2. Observe early warning signs; distinguish isolated weakness from broad deterioration.
3. Assess VIX, near/second-month futures, breadth, sectors, and credit together.
4. Select an instrument—or reduce exposure / wait—and explain why it fits the risk.
5. Manage the position through continued stress, changing Greeks, and changing market evidence.
6. Evaluate partial monetization, rolling, and the difference between hedge gains and portfolio losses.
7. Stage re-entry as participation improves; avoid assuming one strong session confirms recovery.
8. Respond to renewed stress and reconcile the final portfolio.

### Required simulation state

- Underlying holdings, quantities, prices, and market values.
- Cash and Treasury bills, including amounts committed or released.
- Option positions: underlying, strike, expiration, contracts, premium paid, current mark, and modeled Greeks.
- Futures positions, contract month, entry price, current mark, and position direction.
- Realized and unrealized P&L by position and in aggregate.
- Total portfolio value, allocation, exposure, and liquidity.
- Decision history, rationale, assumptions, and review/invalidation conditions.

### Accounting and calculation controls

- Option premium paid = quoted premium × contract multiplier × contracts.
- Long-option maximum loss is premium paid, excluding costs.
- Expiration breakeven must be shown separately from interim mark-to-market value.
- Delta-equivalent shares = delta × contract multiplier × contracts; label as local sensitivity, not guaranteed hedge coverage.
- Calendar spread must define spread (e.g., second month minus near month), legs, and position sign before calculating P&L.
- Closing proceeds are not all profit: separate returned premium/capital from realized gain or loss.
- Reconcile all holdings, cash, and positions to total portfolio value after every state transition.

## 6. Instructional method and assessment design

Each interactive decision round follows this sequence:
1. Present a concise market and portfolio snapshot.
2. Ask one focused, open-ended decision question.
3. Capture the learner's reasoning and assumptions.
4. Evaluate strengths, omissions, contradictions, and alternative interpretations.
5. Teach the relevant concept or calculation.
6. Advance the scenario using predefined, auditable state transitions.
7. Record the decision and ask what evidence would change the learner's view.

### Feedback rubric

| Dimension | Evidence of strong performance |
|---|---|
| Diagnosis | Integrates signals; distinguishes facts from interpretation; notices conflicts |
| Instrument fit | Instrument addresses the stated risk and horizon |
| Sizing | Considers exposure, cost, liquidity, and maximum loss |
| Timing | Considers volatility premium, expiration, and uncertainty |
| Management | Defines review, adjustment, and exit conditions |
| Uncertainty | Identifies failure modes and what would invalidate the thesis |

Assess reasoning quality, not whether the simulated market subsequently moves in the learner's favor. A sound decision can lose money; a weak decision can be lucky.

## 7. Entry diagnostics, progression, and completion

Use a short diagnostic to place learners on a recommended path. Do not infer derivatives proficiency from age, wealth, job title, or years investing. Beginners may complete all units; experienced learners may test out of selected introductory explanations but must still demonstrate the relevant outcomes.

**Unit completion standard:** explain the concept in plain language, apply it to a fresh example, identify a limitation, and defend a decision with review conditions.

**Course completion standard:** pass the capstone defense and demonstrate accurate portfolio reconciliation, sound instrument reasoning, and explicit treatment of uncertainty. Any completion record must not imply professional licensing or trading competence.

## 8. Source reconciliation and technical review backlog

The available v0.1 blueprint confirms the intended seven-unit foundations sequence, advanced practicum themes, and capstone architecture. It does not contain the full original lesson transcripts, all prior scenario states, or every worked option example. The following work remains before curriculum v1.0:

- Recover and reconcile the original seven lessons and the subsequent advanced/capstone conversations.
- Preserve the learner's key decision points and instructor feedback as teaching cases, not as universal answers.
- Independently verify VIX calculation/settlement descriptions, futures mechanics, VIX ETP mechanics, and option examples against authoritative exchange and options-industry sources.
- Recalculate every premium, breakeven, Greek illustration, hedge sensitivity, futures P&L, and portfolio state.
- Build a misconception library, glossary, source register, and answer-quality rubric.
- Pilot at least one foundational vertical slice and one multi-round capstone.

## 9. Responsible-use and publication requirements

- Educational purposes only; not investment, tax, or legal advice.
- Options and futures involve substantial risk; long options can expire worthless and short derivatives can create losses beyond initial capital.
- All initial market data, quotes, and portfolios are hypothetical and must be labeled accordingly.
- Do not solicit actual account numbers, holdings, balances, or personal financial details.
- Do not generate personalized buy/sell/hold instructions or trading signals.
- If live/delayed data is introduced later, address licensing, attribution, timestamps, stale-data handling, and separation from simulation.
- Technical content requires a dated source register and review before public release.

## 10. Recommended repository structure

```text
vix-market-risk-course/
  README.md
  00-governance/
    course-blueprint.md
    change-log.md
    source-register.md
    decisions-and-open-issues.md
  01-curriculum/
    detailed-curriculum-map.md
    learning-objectives.md
    glossary.md
    prerequisite-map.md
  02-instructor-manual/
    tutor-persona-and-rules.md
    feedback-rubric.md
    misconception-library.md
  03-lessons/
    foundations/
    advanced-practicum/
    capstone/
  04-scenarios/
    scenario-schema.md
    scenario-data/
    validation-tests/
  05-assessments/
    diagnostics/
    knowledge-checks/
    capstone-rubric.md
  06-product/
    product-requirements.md
    privacy-and-safety.md
    platform-evaluation.md
  07-releases/
    pdf/
```

## 11. Open design decisions

Recommended working defaults: broad public audience with a beginner on-ramp; self-paced; hypothetical data first; private pilot before public release; platform-independent content; no formal certificate in the first release.

Decisions still to make: final audience emphasis, course duration, public/free/paid model, learner progress persistence, instructor voice options, branding, and whether a completion record is offered.

## 12. Version history

- **v0.1 — December 15, 2026:** Initial product and curriculum blueprint.
- **v0.2 — December 15, 2026:** Expanded lesson-level map, objectives, prerequisites, assessments, capstone sequence, accounting controls, and repository structure.

---

**Status note:** v0.2 is a detailed working map, not yet an approved public curriculum. It must be reconciled against the original course conversations and undergo technical review before release.