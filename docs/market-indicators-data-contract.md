# Market Indicators Lab — Data Contract (Prototype 1)

**Status:** Initial schema proposal  
**Date:** 2026-12-16  
**Related specification:** interactive-market-indicators-lab-spec.md

This contract defines the minimum normalized data format for the first browser prototype. It is intentionally provider-neutral. Provider-specific downloads should be transformed into this format by a repeatable import step.

## 1. Design rules

- Keep source observations separate from derived indicators.
- Every row must have a trading date, instrument/series identifier, value, and data classification.
- Preserve provider, source, frequency, units, timezone/session convention, and adjustment method in dataset metadata.
- Do not silently fill missing observations.
- Do not use future observations when calculating or replaying a historical session.
- Store original source files unchanged alongside normalized output where licensing permits.
- Never represent sample or hypothetical rows as historical market data.

## 2. Daily OHLCV bars

Canonical CSV filename: daily_bars.csv

Required columns:

| Column | Type | Meaning |
|---|---|---|
| date | YYYY-MM-DD | Exchange trading date |
| symbol | string | Example: SPY, QQQ, XLK |
| open | decimal | Session open |
| high | decimal | Session high |
| low | decimal | Session low |
| close | decimal | Session close |
| volume | integer or blank | Reported volume, if available |
| currency | string | Usually USD |
| adjustment | string | raw, split_adjusted, or total_return_adjusted |
| classification | string | historical, sample, hypothetical, or live |
| dataset_id | string | References dataset metadata |

Validation:
- high must be greater than or equal to open, close, and low.
- low must be less than or equal to open, close, and high.
- Prices must be positive.
- Volume must be non-negative when present.
- One row per date, symbol, and adjustment method.
- Do not mix adjusted and unadjusted prices in a single series.

## 3. Indicator observations

Canonical CSV filename: indicator_observations.csv

Required columns:

| Column | Type | Meaning |
|---|---|---|
| date | YYYY-MM-DD | Observation date |
| series_id | string | Stable identifier, e.g. VIX_CLOSE or NYSE_AD_LINE |
| value | decimal | Numeric observation |
| unit | string | points, percent, basis_points, issues, or provider-defined unit |
| frequency | string | daily, weekly, monthly, or event |
| classification | string | historical, sample, hypothetical, or live |
| dataset_id | string | References dataset metadata |

Optional columns:
- observation_time_utc — ISO 8601 timestamp when time-of-day matters.
- source_revision — provider revision or vintage identifier.
- note — short data-quality or methodology note.

Series definitions belong in metadata, not in hard-coded chart labels. For example, an advance-decline series must identify the exchange and whether it is a daily net advance-decline figure or a cumulative line.

## 4. VIX futures settlements

Canonical CSV filename: vix_futures.csv

Required columns:

| Column | Type | Meaning |
|---|---|---|
| trade_date | YYYY-MM-DD | Trading date |
| contract_symbol | string | Provider contract identifier |
| expiration_date | YYYY-MM-DD | Contract expiration |
| settlement | decimal | Official settlement value |
| classification | string | historical, sample, hypothetical, or live |
| dataset_id | string | References dataset metadata |

Derived maturity_days is calculated from trade_date and expiration_date. Do not store a hand-entered maturity value as authoritative.

A term-structure chart must use contracts that were actually listed and available on the selected trade date. Do not use a continuous futures symbol as a substitute for individual contract history unless the continuous-series construction and roll method are explicitly disclosed.

## 5. Dataset metadata

Canonical JSON filename: datasets.json

Each dataset entry should contain:
- dataset_id
- display_name
- provider
- source_url or source_reference
- instrument_or_series_scope
- historical_start_date
- historical_end_date
- frequency
- timezone
- session_convention
- currency_or_units
- adjustment_method
- classification
- retrieved_at_utc
- license_notes
- known_limitations
- schema_version

The UI should expose the dataset name, provider, classification, frequency, and known limitations from this metadata.

## 6. Derived calculations for the prototype

All derived values must be deterministic and covered by tests.

### Daily percentage change

For a series with valid consecutive observations:

percentage_change[t] = (value[t] / value[t-1] - 1) * 100

Do not calculate across a missing observation as though the sessions were consecutive. The implementation should either use the immediately preceding valid trading-session observation and disclose that convention, or leave the value unavailable.

### Sector relative performance

For each selected symbol:

relative_return[t] = (close[t] / close[base_date] - 1) * 100

The comparison window's base date must be visible. If a symbol lacks a valid observation on the base date, show it as unavailable rather than silently selecting a different base date.

### VIX change

Display both:
- Point change: VIX[t] - VIX[t-1]
- Percentage change: (VIX[t] / VIX[t-1] - 1) * 100

These are different measures and must not be conflated.

### VIX futures curve slope

For an initial simple view, display the difference between the second listed contract settlement and the first listed contract settlement for the selected trade date. Label the exact contracts and expirations used. A positive difference indicates the second contract is higher than the first; a negative difference indicates the reverse.

Do not label a single two-contract spread as the entire curve's shape. The full curve should be plotted whenever sufficient contract observations exist.

## 7. Replay contract

Replay is driven by an ordered list of available trading dates, not calendar-day increments.

At replay date T:
- Charts may display observations dated on or before T only.
- Indicators must be calculated using only data available on or before T.
- No future annotations or future event outcomes should be shown.
- Missing values remain missing.
- The selected date and the latest observation date for each series must be distinguishable when a series has a lower frequency or publication lag.

## 8. Sample data policy

The initial UI may use generated sample data to test chart behavior. Every sample dataset must:
- Have classification set to sample.
- Be labeled visibly as illustrative.
- Avoid real company/news/event claims.
- Never be used to make claims about actual historical market behavior.

Replace sample datasets with source-verified historical data only after the source and usage rights have been reviewed.
