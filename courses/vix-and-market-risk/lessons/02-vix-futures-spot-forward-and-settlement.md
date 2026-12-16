---
course_id: vix-and-market-risk
lesson_id: vix-02-vix-futures-spot-forward-and-settlement
lesson_number: 2
lesson_version: 0.1.0
---

# Lesson 2 — VIX Futures: Spot, Forward Exposure, and Settlement

**Course:** VIX & Market Risk  
**Part:** I — VIX Foundations  
**Status:** Draft for technical review and pilot  
**Estimated learner time:** 45–60 minutes  
**Prerequisites:** Lesson 1 — What the VIX Measures

---

## Lesson purpose

Understand why the spot VIX and VIX futures are different prices, what a VIX futures contract represents, and why a futures price should not be treated as a guaranteed forecast of future spot VIX.

This lesson establishes the foundation for the next lesson on term structure, contango, backwardation, and calendar spreads.

## Learning objectives

By the end of this lesson, the learner should be able to:

1. Distinguish the spot VIX index from a VIX futures contract.
2. Explain what a VIX futures price represents in market terms.
3. Explain why spot VIX and futures can differ without either being incorrect.
4. Describe the basic cash-settled futures P&L calculation using the contract multiplier.
5. Explain the role of the Special Opening Quotation (SOQ) in final settlement.
6. Identify the risks of assuming that a futures contract must converge to today's spot VIX.

## 1. Start with the distinction

The spot VIX is a calculated index value based on current SPX option quotations. It is a measure of the market's current, option-implied estimate of approximately 30-day S&P 500 volatility.

A VIX futures contract is different. It is an exchange-traded contract with a specified future expiration and a final settlement value linked to the VIX calculation at that future settlement date.

A futures price therefore reflects the market's current pricing of the VIX settlement value for that contract's expiration. It is not simply today's spot VIX carried forward, and it is not a promise that spot VIX will equal the futures price on a particular future date.

### The key distinction

| Spot VIX | VIX futures |
|---|---|
| Calculated index level | Exchange-traded futures contract |
| Uses current SPX option quotations | Price reflects market pricing for a future VIX settlement |
| No direct ownership of the index | Contractual long or short futures exposure |
| No expiration as an index reading | Has a defined expiration and settlement process |
| Not directly buyable like a stock | Can be bought or sold as a futures contract, subject to access and risk requirements |

## 2. Why can spot VIX and futures differ?

Imagine the spot VIX is 18 while a VIX futures contract expiring in two months trades at 21.

This does not mean the futures market is predicting with certainty that spot VIX will be 21 in two months.

The futures price reflects a combination of factors, including:

- Market participants' expectations about volatility at the contract's settlement horizon.
- The premium or discount investors are willing to pay to transfer volatility risk.
- Hedging demand and positioning.
- Uncertainty about the distribution of future volatility.
- Supply, demand, liquidity, and the specific contract's remaining time to settlement.

The futures price is the price at which the contract trades now. Its relationship to the future settlement value is not a guaranteed unbiased forecast.

A useful question is not simply, "Where is spot VIX today?" It is also, "What future VIX settlement level is already reflected in this contract's price, and what would have to happen for this position to make money?"

## 3. A futures contract is exposure, not ownership of the index

A VIX futures position does not give the holder ownership of a basket of stocks, SPX options, or a VIX index portfolio.

It creates a contractual obligation whose value changes as the futures price changes. Futures positions are marked to market, and losses can require additional funds. Leverage means a relatively small price move can create a material gain or loss relative to the margin posted.

For the standard Cboe VX futures contract, the contract multiplier is $1,000 per VIX point. Always verify the current contract specifications before using a live contract or building a calculation. Other volatility products can have different multipliers.

### Simplified P&L example

Assume a hypothetical standard VX futures position:

- Entry futures price: 20.00
- Later futures price: 22.00
- Position: Long one contract
- Contract multiplier: $1,000 per point

\[
\text{P\&L} = (\text{Exit price} - \text{Entry price}) \times \text{Multiplier} \times \text{Contracts}
\]

\[
(22.00 - 20.00) \times 1{,}000 \times 1 = \$2{,}000
\]

The long position has a hypothetical gain of $2,000 before fees and other costs.

If the futures price instead falls from 20.00 to 18.00:

\[
(18.00 - 20.00) \times 1{,}000 \times 1 = -\$2{,}000
\]

The long position has a hypothetical loss of $2,000 before fees and other costs.

For a short position, reverse the sign:

\[
\text{Short P\&L} = (\text{Entry price} - \text{Exit price}) \times \text{Multiplier} \times \text{Contracts}
\]

**Margin is not the maximum possible loss.** The margin deposit is collateral for the futures position. It should not be confused with the contract's notional exposure or a guaranteed loss limit.

## 4. What happens at expiration?

VIX futures are cash-settled. The final settlement value is determined using a Special Opening Quotation (SOQ) of the VIX, calculated under Cboe's settlement methodology using opening prices of eligible SPX options.

This is an important distinction:

- The spot VIX displayed during an ordinary trading session is calculated using the spot index methodology and current option quote midpoints.
- The final settlement value for an expiring VIX futures contract is calculated using a special opening process and a defined set of SPX option prices.

The settlement value can differ from the spot VIX value observed immediately before or after the opening process. This is not necessarily an error; the calculations use different procedures and inputs.

The final cash settlement amount is based on the difference between the futures contract's final mark and the SOQ settlement value, multiplied by the contract multiplier, subject to the exchange's rules.

## 5. Why "futures must converge to today's spot" is wrong

A common error is to assume that a VIX futures contract priced at 21 must eventually fall to today's spot VIX of 18.

That is not the correct convergence concept.

As a contract approaches expiration, its price becomes increasingly tied to the VIX settlement value that will be calculated at that future expiration. Today's spot VIX is not the fixed destination.

Consider two hypothetical paths:

| Time | Spot VIX | Near futures | What this illustrates |
|---|---:|---:|---|
| Today | 18 | 21 | Futures above current spot |
| Later, calm market | 16 | 18 | Both have declined; futures still above spot |
| At settlement | 17 | 17* | Futures settles to its settlement value |

*Illustrative only. Actual settlement is based on the SOQ, not a promise that the intraday spot VIX will equal the settlement value.

Or, under a stress event:

| Time | Spot VIX | Near futures | What this illustrates |
|---|---:|---:|---|
| Today | 18 | 21 | Futures above current spot |
| Later, stress rises | 32 | 30 | Spot and futures both rise; futures is below spot |
| At settlement | 28 | 28* | Contract settles to the final settlement value |

The futures price can move up or down. The contract's path depends on new information, volatility repricing, risk premium, and time remaining.

## 6. The question to ask before interpreting a futures quote

Do not stop at "futures are higher than spot."

Ask:

1. Which contract expiration am I looking at?
2. How many days remain until settlement?
3. What is the current spot VIX?
4. What is the price of the next contract?
5. Is the curve rising, falling, or changing shape?
6. What has changed in the underlying market evidence?
7. What is the actual thesis: a move in volatility, a change in the curve, or a convergence relationship?
8. What is the maximum plausible loss and what is the exit condition?

The next lesson will formalize the curve and spread calculations.

## 7. Guided practice — learner first

### Scenario

All values are hypothetical.

- Spot VIX: 18.0
- Near-month VIX futures: 20.5
- Second-month VIX futures: 21.4
- S&P 500: up 0.3% today
- Advance/decline line: modestly positive
- Technology and financials: mixed
- No major event information has been supplied.

**Learner prompt**

Explain what the near-month futures price of 20.5 tells you—and what it does not tell you—when spot VIX is 18.0.

Do not yet recommend a trade. Identify the contract-specific information you would want before forming a view.

### Tutor behavior

Wait for the learner's answer. Then:

1. Confirm whether the learner distinguishes a current index calculation from a future-expiring contract.
2. Challenge any statement that the futures price guarantees future spot VIX.
3. Ask the learner to identify the contract expiration and time remaining.
4. Ask whether the learner is expressing a view on volatility level, term structure, or convergence.
5. Explain that the next contract at 21.4 adds information about the curve, but that interpretation belongs to the next lesson.
6. Provide a model response only after evaluating the learner's own reasoning.

## 8. Knowledge check

**Question 1.** Spot VIX is 17 and a two-month VIX futures contract trades at 21. Which statement is most accurate?

A. The futures contract guarantees spot VIX will be 21 in two months.  
B. The futures contract is priced for a future settlement exposure and can differ from current spot VIX.  
C. The futures contract must decline to 17 before expiration.  
D. The spot VIX calculation is incorrect.

**Question 2.** A hypothetical long VX futures contract is entered at 19.00 and closed at 20.25. With a $1,000 multiplier, what is the simplified P&L for one contract?

A. +$125  
B. +$1,000  
C. +$1,250  
D. +$20,250

**Question 3.** What is the final settlement value for an expiring VIX futures contract based on?

A. The previous day's closing spot VIX.  
B. The S&P 500's percentage return on expiration day.  
C. A Special Opening Quotation calculated under Cboe's settlement methodology.  
D. The average of all VIX futures prices.

**Question 4.** Why is futures margin not the same as maximum loss?

A. Margin is collateral supporting the position; losses can exceed the initial margin deposit.  
B. Margin is the amount the exchange guarantees the trader will earn.  
C. Futures contracts cannot lose more than their margin.  
D. Margin is the same as the contract multiplier.

### Answer key and explanations

- **1 — B.** Futures are contracts priced for a future settlement, not a guaranteed spot forecast.
- **2 — C.** (20.25 − 19.00) × $1,000 × 1 = $1,250.
- **3 — C.** Cboe determines the final settlement using the SOQ process.
- **4 — A.** Margin is collateral, not a cap on losses.

## 9. Lesson completion criteria

A learner completes this lesson when they can:

- Explain the difference between spot VIX and VIX futures.
- Describe why futures can trade above or below spot.
- Calculate a simple long and short futures P&L using the correct multiplier.
- Explain why margin is not maximum loss.
- Describe the SOQ settlement process at a high level.
- Reject the claim that a futures contract must converge to today's spot VIX.

## 10. Instructor notes and technical guardrails

- Use "market pricing for a future VIX settlement" rather than calling futures a certain forecast.
- Avoid claiming that futures are always an unbiased expectation of future spot VIX.
- Distinguish the spot VIX methodology from the SOQ used to settle VIX derivatives.
- State the exact contract multiplier in every numerical exercise. The standard VX multiplier is $1,000 per index point; verify current specifications and do not reuse it for other products.
- Explain that margin is collateral and futures losses can exceed the initial margin deposit.
- Keep examples hypothetical and do not imply that futures are appropriate for a particular learner.
- Do not conflate the standard VX futures contract with VIX options, VIX ETFs/ETNs, or options on VIX futures.

## References

1. Cboe, [VIX Futures](https://www.cboe.com/tradable-products/vix/vix-futures) — overview and settlement description.
2. Cboe, [VIX Futures Contract Specifications](https://www.cboe.com/tradable_products/vix/vix_futures/specifications) — contract multiplier, final settlement, and delivery details.
3. Cboe, [VIX FAQ](https://www.cboe.com/tradable_products/vix/faqs) — last trading day and SOQ explanation.
4. Cboe, [VIX Methodology](https://cdn.cboe.com/api/global/us_indices/governance/VIX_Methodology.pdf) — distinction between spot VIX calculation and final settlement value.

**Review status:** Drafted for instructional use. Confirm contract specifications and exchange rules before public release.
