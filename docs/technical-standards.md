# Technical Accuracy, Simulation, and Safety Standards

**Status:** Working draft  
**Applies to:** All Market Risk Lab course materials and simulations

## Market-data and concept accuracy

- Describe VIX as an estimate of approximately 30-day expected S&P 500 volatility implied by SPX option prices, expressed as an annualized percentage. Do not describe it as a directional forecast.
- Distinguish spot VIX from VIX futures. Futures prices reflect market pricing for future settlement and are not simply predictions of the future spot index.
- Explain contango and backwardation as term-structure states, not standalone buy/sell signals.
- Distinguish VIX futures, VIX options, and volatility-linked ETPs. Explain product-specific settlement, daily objective, roll, compounding, and path-dependence where relevant.
- Explain option Greeks as local sensitivities to specified inputs, not guarantees or fixed probabilities.
- Treat breadth, advance/decline measures, sectors, credit, price action, and volatility as contextual evidence. No one indicator proves institutional intent or predicts the next move.
- Treat Bitcoin/equity correlation and safe-haven behavior as regime-dependent hypotheses, not permanent properties.

## Options and futures examples

- State contract multiplier, underlying, expiration, strike, premium, and whether quoted values are hypothetical.
- Show the difference between premium paid, current mark, closing proceeds, realized P&L, and remaining position value.
- Explain assignment, exercise, settlement, liquidity, and expiration risks where applicable.
- For futures examples, make notional exposure, multiplier, margin, mark-to-market, and gap risk explicit.
- For calendar spreads, state the spread sign convention before discussing direction or P&L. Include a worked example and test both widening and narrowing cases.
- Never imply that a hedge eliminates all portfolio loss. Discuss imperfect correlation, basis risk, timing, sizing, and cost.

## Simulation accounting controls

Maintain separate, auditable records for:

- Underlying holdings and quantities.
- Cash and Treasury-bill holdings.
- Option and futures positions, including contract details.
- Premiums paid or received and transaction costs.
- Current marks and closing cash flows.
- Realized and unrealized P&L.
- Portfolio market value and total account value.
- Delta-equivalent exposure where used, with assumptions stated.
- Maximum loss or a clearly described risk bound where calculable.

Do not count the full proceeds from closing an option as profit. Reconcile the original cost, any adjustments, and closing proceeds. Keep hedge P&L separate from losses or gains in the underlying portfolio before calculating combined results.

The initial capstone portfolio is a teaching baseline only: S&P 500 ETF $90,000; Nvidia $35,000; other technology stocks $25,000; Bitcoin $20,000; short-term Treasury bills $30,000; total $200,000. It is not a model portfolio or recommendation.

## Hypothetical-data policy

- Label every simulated quote, price, option chain, event, portfolio, and performance figure as hypothetical.
- Do not mix live market data into a hypothetical scenario without clearly separating the two.
- Preserve scenario inputs and calculation rules so results can be reproduced.
- Validate calculations with independent tests, including boundary cases and adverse outcomes.

## Safety and educational boundaries

Market Risk Lab is educational content, not individualized financial, investment, tax, or legal advice. It does not recommend that a learner buy, sell, or hold a specific security or derivative. It does not provide live trading signals or execute trades.

Options and futures can involve substantial risk, including loss of the entire premium, losses beyond initial capital in some strategies, leverage, liquidity constraints, and complex tax treatment. Explain relevant risks before asking learners to make simulated choices.

Do not imply that historical relationships will persist or that any framework guarantees returns or prevents losses. Encourage learners to verify current product specifications and consult qualified professionals for personal decisions.

## Source and review requirements

- Maintain a source register for definitions, product mechanics, exchange specifications, formulas, and regulatory disclosures.
- Prefer primary sources such as Cboe, OCC, CME Group, SEC, FINRA, and issuer prospectuses for instrument mechanics.
- Record the source date and the date last reviewed.
- Require a technical review for material formulas, option/futures settlement explanations, and product-specific claims.
- Record corrections in the changelog and link them to the affected lesson or scenario.