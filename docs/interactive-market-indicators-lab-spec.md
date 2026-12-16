# Interactive Market Indicators Lab — Product Specification

**Status:** Initial product direction  
**Date:** 2026-12-16  
**Project:** Market Risk Lab  
**Track:** Path 1 — Interactive Market Indicators and Charting Website

## 1. Purpose

Build a browser-based market-analysis laboratory that lets a learner investigate how volatility, index price action, market breadth, sector leadership, credit conditions, and the VIX futures curve interact.

The first release is a **historical, replayable learning and analysis tool**. It is not a brokerage terminal, trade execution system, investment-advice engine, or substitute for licensed real-time market data.

The site may run locally on the learner's computer. It should be independently useful and should not be coupled to the Tauri desktop course application, although the two products may later share course concepts and selected components.

## 2. Core user experience

The learner selects a historical date range and studies synchronized market panels. A shared date cursor or selected session updates every panel to the same date.

The learner should be able to:
- See what the S&P 500 and Nasdaq were doing.
- Compare spot VIX with index price action and changes in volatility.
- Inspect VIX futures term structure and identify contango, flattening, backwardation, and steepening.
- Determine whether market weakness is broad-based or concentrated in a few sectors.
- Compare sector performance and rotation.
- Assess whether credit markets confirm or contradict the equity-market signal.
- Add event annotations and save observations to a dated market journal.
- Replay a period session by session without seeing future data.

The interface should encourage interpretation, not produce simplistic buy/sell signals.

## 3. Initial dashboard layout

### A. Market overview strip
Display, for the selected session:
- SPY (or a clearly identified S&P 500 index proxy)
- QQQ (or a clearly identified Nasdaq-100 proxy)
- Spot VIX
- Daily percentage change for each
- Session date and data timestamp/status

### B. Main synchronized chart
A large price chart with selectable instrument and timeframe. Initial timeframe: daily bars. Support overlays such as moving averages only when their definitions are documented.

### C. Volatility panel
- Spot VIX history
- Daily point and percentage change
- Configurable rate-of-change / velocity view
- Optional realized-volatility comparison when a reproducible calculation and source series are available

### D. VIX futures term-structure panel
- Available contract maturities for the selected date
- Futures curve plotted by expiration/maturity
- Front-to-second-month spread and curve slope
- Clear labels for contango, backwardation, flattening, and steepening

Do not substitute today's futures curve for a historical date. If historical contract data is unavailable, mark the panel unavailable for that date rather than fabricating a curve.

### E. Breadth panel
Where reliable historical series are licensed and available:
- Advance-decline line
- Advancing versus declining issues
- New highs versus new lows
- Breadth divergence relative to SPX/SPY

Show the exchange/universe and calculation methodology. Do not combine NYSE and Nasdaq breadth into one unlabeled series.

### F. Sector rotation panel
Compare sector ETFs or documented sector indices:
- XLK — Technology
- XLF — Financials
- XLE — Energy
- XLI — Industrials
- XLU — Utilities
- XLY — Consumer Discretionary
- XLP — Consumer Staples
- XLV — Health Care
- XLB — Materials
- XLRE — Real Estate

Show relative performance over a user-selected period, preferably normalized to 0% at the beginning of the comparison window. Include SPY as a benchmark.

### G. Credit and rates panel
Potential series, subject to source validation:
- High-yield option-adjusted spread
- Investment-grade option-adjusted spread
- Treasury yields (selected maturities)
- Optional Treasury curve spread

Identify the exact series, units, frequency, and publication lag. Credit spreads may be weekly or monthly; never imply daily observations when the source does not provide them.

### H. Event and context timeline
Allow annotations for major economic releases, Fed decisions, geopolitical events, and notable market sessions. Separate source-verified event records from user-created notes.

## 4. Historical replay and cross-panel interaction

This is the defining capability.

- A common date selection controls all panels.
- Hovering or selecting a session displays aligned values across panels.
- A date-range selector changes the comparison window.
- A replay control advances one trading session at a time.
- A user can pause, step backward, and step forward.
- Future observations must not be visible during replay mode.
- Missing observations are visibly marked; do not silently forward-fill market series.
- Every panel must display its own data coverage and source status.

Example learning exercise:

> SPY is down 1.5%, spot VIX is 24, breadth is deteriorating, and the VIX futures curve is flattening. Is the weakness broad or concentrated? Does credit confirm the equity signal? What additional evidence would change your assessment?

The application should let the learner inspect each relevant series on the same date and write a reasoned interpretation.

## 5. Data strategy

### Initial release: historical-first

Use daily historical data first. Intraday feeds and live streaming are explicitly deferred.

Start with a small, well-documented set of series and expand only when coverage, quality, licensing, and historical availability are confirmed.

Candidate data families:
- SPY and QQQ daily OHLCV, with split/dividend adjustment policy documented.
- Spot VIX daily close and, where available, OHLC.
- Sector ETF daily OHLCV.
- Historical VIX futures settlements by contract and expiration.
- Exchange-specific breadth series.
- Credit spreads and Treasury yields from authoritative public series where suitable.

Potential providers and sources must be evaluated individually. Examples to investigate include Cboe for VIX and futures data, Federal Reserve/FRED for selected macro-credit and Treasury series, and licensed market-data vendors for equity, ETF, and breadth history. These are candidates, not confirmed entitlements.

Before integrating any source, document:
1. Instrument/series definition and symbol.
2. Provider and source URL or API.
3. Historical start date and frequency.
4. Timestamp, timezone, and market-session convention.
5. Whether values are raw, adjusted, calculated, delayed, or revised.
6. Missing-data and correction behavior.
7. License terms, storage rights, display rights, and redistribution restrictions.
8. Refresh method and last successful update.

No source should be represented as real-time unless the actual entitlement and feed support real-time delivery.

### Data classification

Every observation must be labeled as one of:
- historical — source-backed past market observation.
- sample — illustrative sample data created for interface development.
- hypothetical — invented teaching scenario.
- live — only when a verified live feed is actually connected.

Never blend classifications silently. Sample and hypothetical data must be visibly labeled in the UI.

### Data integrity

- Store original provider values and source metadata.
- Preserve contract identifiers and expiration dates for futures.
- Do not stitch futures contracts into a continuous series without documenting the roll method.
- Do not use today's constituent list or sector classification to imply historical membership without qualification.
- Record timezone and trading date explicitly.
- Avoid look-ahead bias in replay and derived indicators.
- Derived calculations must be deterministic, documented, and independently testable.

## 6. Technical direction

Initial recommendation:
- **Frontend:** React + TypeScript.
- **Build tooling:** Vite.
- **Charts:** evaluate TradingView Lightweight Charts and one multi-series alternative against synchronization, annotations, performance, accessibility, and license requirements before committing.
- **Data processing/import:** Python for initial CSV/API ingestion and validation; keep transformations reproducible.
- **Storage:** local files initially (CSV/Parquet) with a small local metadata/index database if needed. Avoid introducing a server/database before the user experience requires it.
- **Runtime:** local browser app first; design so it can later be hosted as a web application.

Keep the dashboard as a separate application/workspace from the Tauri desktop course app. Shared UI or data packages can be considered after the first working prototype, not before.

## 7. MVP scope

### Include
1. Local browser launch.
2. Daily historical chart for SPY and QQQ.
3. Spot VIX chart aligned to the same date axis.
4. Sector relative-performance comparison.
5. Shared crosshair/date selection.
6. Historical date-range selection.
7. A simple session-by-session replay control.
8. Data source and classification labels.
9. CSV import for supported schemas.
10. A small set of clearly labeled sample datasets so the UI can be developed and tested before vendor data is licensed.

### Design now, implement after MVP
- Historical VIX futures term structure.
- Advance/decline and new-high/new-low breadth.
- Credit spreads and Treasury curve.
- Event timeline and annotation workflow.
- Saved watchlists and user-defined chart layouts.

These are important to the final product, but their data coverage and licensing must be validated before they are treated as MVP dependencies.

### Defer
- Real-time quotes and streaming.
- Intraday brokerage volume and order-flow analytics.
- Broker connections or trade execution.
- Options chains and options analytics.
- AI-generated market commentary.
- User accounts, cloud sync, and public hosting.

## 8. Acceptance criteria for the first working prototype

A prototype is successful when a user can:
1. Launch the application locally in a browser.
2. Load a labeled historical or sample dataset.
3. Select SPY or QQQ and view daily price history.
4. View spot VIX on an aligned date axis.
5. Select a date and see the corresponding values in both panels.
6. Compare sector performance over a chosen period.
7. Step through sessions using replay controls.
8. Identify missing observations and data classification.
9. Import a correctly formatted CSV and receive useful validation errors for malformed data.
10. Confirm that no sample or hypothetical observation is presented as a real market quote.

## 9. Development sequence

1. Create the standalone React/TypeScript/Vite project.
2. Define and document the canonical daily-bar and indicator data schemas.
3. Build the dashboard shell with sample data explicitly labeled.
4. Implement synchronized SPY/QQQ and VIX charts.
5. Implement sector relative-performance comparison.
6. Implement historical replay and no-look-ahead behavior.
7. Add CSV import and validation.
8. Evaluate and integrate verified historical data sources one at a time.
9. Add futures, breadth, credit, and event panels after source coverage is proven.

## 10. Product principles

- Historical evidence before live-market spectacle.
- Context over isolated indicators.
- Show the data and its limitations; do not hide gaps.
- No unexplained composite risk score.
- No automatic buy/sell instruction.
- Reproducible calculations and replayable sessions.
- Every chart should answer a meaningful market-structure question.
- The learner should be able to challenge an interpretation by inspecting the underlying data.
