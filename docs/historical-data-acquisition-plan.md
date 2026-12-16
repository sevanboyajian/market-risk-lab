# Historical Market Data Acquisition Plan

**Status:** Planning / pricing validation  
**Scope:** Market Indicators Lab historical-data replacement  
**Decision:** Exchange-origin data is preferred, subject to reasonable one-time cost and acceptable usage rights. No paid order is authorized by this document.

## 1. Objectives

Replace deterministic synthetic market series with verified historical observations. Every imported dataset must carry source, coverage, frequency, timezone/session convention, units, adjustment policy, classification, retrieval date, license notes, and known limitations.

The dashboard must never label sample or hypothetical values as historical or live. Missing observations must remain missing rather than being silently interpolated.

## 2. Initial instrument scope

### Cash / ETF reference series
- SPY and QQQ daily OHLCV.
- Ten sector ETFs: XLK, XLF, XLE, XLI, XLU, XLY, XLP, XLV, XLB, XLRE.
- VIX spot daily close and, where available, OHLC.

### CME S&P derivatives
- E-mini S&P 500 (ES) individual contract daily settlements, volume, and open interest.
- Options on ES: daily contract-level records with expiration, strike, put/call, settlement/price, volume, and open interest where offered.
- Preserve individual expirations and contract identifiers. Do not substitute a back-adjusted continuous futures series for the underlying contract history.
- A continuous front-month view may be calculated as a separate derived series, with roll dates and methodology disclosed.

### Cboe listed index and ETF options
- SPX / SPXW and SPY options.
- Daily option chain observations: expiration, strike, call/put, bid/ask, sizes, OHLC/last where supplied, volume, open interest.
- Optional 15:45 ET implied volatility and Greeks (delta, gamma, theta, vega, rho), if the incremental price is reasonable and calculation methodology is documented.
- Keep SPX and SPXW roots separate; distinguish standard and weekly expirations.

### Later expansion
- Intraday futures and options quotes/trades.
- Breadth, credit spreads, Treasury yields, and event data after the core data pipeline is proven.

## 3. Preferred vendors and known constraints

### CME Group DataMine
Official entry points:
- https://www.cmegroup.com/datamine.html
- https://www.cmegroup.com/market-data/browse-data/catalog/futures-and-options-data.html
- https://www.cmegroup.com/markets/equities/sp/e-mini-sandp500/settlements

CME DataMine lists futures/options datasets including Settlements, Market by Order, and PCAP. Historical delivery options include API, SFTP, S3, and email. CME describes both one-time historical orders and ongoing subscriptions. Access requires appropriate license agreements / Information License Agreement (ILA).

**Pricing status:** No generally applicable public price was established in this review. Request a written quote for the smallest useful ES settlement and ES options history. Ask for one-time historical purchase pricing separately from any recurring subscription, plus all license, redistribution, non-display, and derived-data restrictions.

CME's public E-mini settlement page and daily volume/open-interest reports can be used for initial pipeline validation. Public reports are not a substitute for a complete licensed historical dataset. Preliminary daily VOI may differ from the official Daily Bulletin the following morning.

### Cboe DataShop
Official product:
- https://datashop.cboe.com/option-eod-summary
- https://datashop.cboe.com/faqs

The Option EOD Summary describes two snapshots (15:45 ET and end-of-day) with NBBO and size; EOD fields include OHLC, volume, VWAP, and open interest. Optional calculations add implied volatility and Greeks at 15:45 ET. The product covers U.S. stock, ETF, and index options disseminated over OPRA, but explicitly excludes options on futures. Historical availability is stated from January 2012.

**Pricing status:** The order form prices selections based on symbols, dates, and add-ons; there is no fixed universal list price. Obtain cart quotes for:
1. SPX and SPXW, one month and one year, with and without Calcs.
2. SPY, one month and one year, with and without Calcs.
3. Combined SPX/SPXW/SPY, one month and one year, with and without Calcs.

Do not purchase a broad OPRA universe. Keep the symbol list restricted to the products used by the dashboard.

**Important index licensing issue:** Cboe's product page notes that underlying bid/ask values for indices are not included by default and that a Cboe Global Indices (CGI) license may be needed for distinct index bid/ask values; the page states CGI fees start at $1,000/month. Do not add this license without confirming whether the dashboard actually needs those fields and whether a lower-cost authorized SPX reference source is suitable.

### Indicative Cboe price checks (not an official quote)
A third-party price-check page accessed 2026-12-16 reported sample cart subtotals for Cboe Option EOD Summary, including approximately:
- SPY one trading day: $6 without Calcs / $10 with Calcs.
- SPY November 2026: $36 / $60.
- SPY full 2025: $145 / $240.
- SPY January 2012–December 2025: $580 without Calcs.
- SPY subscription: $25/month or $250/year without Calcs; $35/month or $350/year with Calcs.
- All symbols: $300/month without Calcs.

These are third-party observations of the dynamic cart, not guaranteed Cboe prices. Re-price directly in the Cboe DataShop cart before any order. The SPY-only examples do not establish SPX/SPXW pricing.

## 4. Purchase gates

No purchase until all the following are answered:

1. Exact start/end dates and symbols / contract families.
2. Exact fields and sampling frequency.
3. One-time historical price, recurring price (if any), taxes/fees, and delivery format.
4. License terms for personal research, local desktop display, sharing screenshots/reports, and any future public course or public website.
5. Whether data can be stored locally, backed up, and used to create derived indicators.
6. Whether derived data can be shared or displayed to other users.
7. Whether expired options and expired futures contracts are included for the full requested period.
8. Data corrections, missing values, and vendor support policy.

Do not assume a personal-use license permits redistribution, public display, or use in a commercial course.

## 5. Recommended low-risk purchase sequence

### Phase A — Free pipeline proof
- Use CME public ES settlement and daily VOI reports to validate import, normalization, date handling, and contract identifiers.
- Use a small, clearly labeled public sample or vendor-provided sample file for parser development.
- Keep the current synthetic dashboard mode available only as an explicitly labeled demo.

### Phase B — Small paid pilot
- CME: request a quote for 1–3 months of ES settlements plus daily volume/open interest, and the smallest practical ES options dataset for the same dates.
- Cboe: price one month of SPX/SPXW and SPY Option EOD Summary, first without Calcs and then with Calcs.
- Buy only after the files' schemas, completeness, and license terms are confirmed.

### Phase C — Extend historical coverage
If the pilot passes validation and the cost is acceptable, extend to 3–5 years initially. Longer history can be considered later based on actual analytical needs and price.

### Phase D — Intraday data
Only consider intraday quote/trade data after daily history is integrated and the dashboard demonstrates a concrete need. Intraday options data can become much larger and more expensive.

## 6. Validation requirements

For every purchased dataset:
- Verify file dates, record counts, symbols, expirations, and contract identifiers.
- Reconcile selected ES settlement / volume / OI records against CME official reports.
- Reconcile selected SPX/SPY option observations against Cboe product samples or independently confirmed records.
- Check duplicate keys, nulls, zero/invalid quotes, crossed markets, stale quotes, and missing sessions.
- Validate option contract multiplier, exercise style, settlement type, and root conventions.
- Confirm whether open interest is trade-date or prior-session published data.
- Preserve source files unchanged; normalize into the project schema in a separate step.
- Record validation results and dataset hashes in dataset metadata.

## 7. Data classification and dashboard behavior

Allowed classifications:
- `historical`: verified, licensed, sourced historical observations.
- `sample`: vendor sample or limited illustrative data.
- `synthetic`: generated demonstration data.
- `hypothetical`: scenario or simulated values.
- `live`: only a verified live feed with appropriate entitlements.

The UI must show classification, provider, as-of date, coverage, and any material delay or limitation. Replay must use only observations available on or before the selected date.

## 8. Implementation sequence

1. Finalize vendor quote requests and license questions.
2. Define normalized schemas for ES futures, ES options, SPX/SPXW options, and SPY options.
3. Build importers and validation reports using sample/free files.
4. Purchase and ingest the smallest approved pilot.
5. Replace synthetic series panel-by-panel; retain an explicit demo toggle.
6. Add historical replay and synchronized date cursor across cash, futures, VIX, and options.
7. Extend coverage only after user review of the real-data dashboard.

## 9. Reference sources

- CME DataMine: https://www.cmegroup.com/datamine.html
- CME Futures and Options data catalog: https://www.cmegroup.com/market-data/browse-data/catalog/futures-and-options-data.html
- CME E-mini S&P 500 settlements: https://www.cmegroup.com/markets/equities/sp/e-mini-sandp500/settlements
- CME daily volume and open interest: https://www.cmegroup.com/market-data/volume-open-interest.html
- Cboe Option EOD Summary: https://datashop.cboe.com/option-eod-summary
- Cboe DataShop FAQs: https://datashop.cboe.com/faqs
