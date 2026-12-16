# Market Risk Lab — Market Indicators Lab

A standalone, local-first browser dashboard for exploring synchronized market indicators.

## Run locally

No package installation, API key, market-data account, or database is required for this first prototype.

1. Download or clone the Market Risk Lab repository.
2. Open `apps/market-indicators-lab/index.html` in a modern browser (Chrome, Edge, or Firefox).
3. Use the date slider, chart cursor, and replay controls to move through the sample sessions.

Alternatively, from the repository root, start a simple local web server:

```bash
python -m http.server 8000
```

Then open:

```text
http://localhost:8000/apps/market-indicators-lab/
```

## Included in Prototype 1

- Synchronized SPY and QQQ normalized price chart.
- Spot VIX chart.
- Illustrative advance/decline breadth proxy.
- Sector relative-performance comparison for the ten SPDR sector ETFs.
- Shared date selection and chart cursor.
- Session-by-session replay with speed control.
- Responsive layout for desktop and smaller screens.

## Important data notice

**All values in this prototype are deterministic synthetic sample data. They are not actual historical market observations, current quotes, or trading signals.** The purpose is to validate the interaction model and dashboard layout before connecting verified historical data sources.

## Planned next steps

- Replace sample data with source-verified historical SPY, QQQ, VIX, and sector ETF series.
- Add CSV import and schema validation.
- Add historical VIX futures term structure.
- Add exchange-specific breadth series.
- Add credit spreads, Treasury yields, and event annotations.
- Preserve no-look-ahead behavior in historical replay.

See the project-level specification at `docs/interactive-market-indicators-lab-spec.md` and data contract at `docs/market-indicators-data-contract.md`.
