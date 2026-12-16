# AI instructor gateway

A small Cloudflare Worker between the Market Risk Lab desktop app and the AI
provider. It is the only place the provider API key exists. The desktop app
holds a revocable per-installation token, never a provider key.

**Current configuration ("Path B", low-cost testing):** Anthropic Claude
Haiku 5.5 for both the scope classifier and the instructor, a $10 prepaid
Anthropic balance with a matching spend limit, and Cloudflare's free Workers
plan. Model names, effort levels and limits are configuration in
`wrangler.toml`, not code.

## What it does for every student message

1. **Authenticate.** Requires `Authorization: Bearer mrl_…`. Tokens are
   stored only as SHA-256 hashes in D1; a token can be suspended or revoked.
2. **Limit and normalize.** 128 KB request cap, strict schema (unknown fields
   rejected), 8,000-character message limit, control and invisible characters
   removed. Per-installation hourly and daily limits and a global daily limit
   (defaults: 40 per hour, 200 per day, 500 per day in total).
3. **Classify scope.** Deterministic rules (prompt injection, trading advice,
   harmful requests) first; then a short classifier call. Challenges,
   confusion and "I don't know" are always in scope.
4. **Answer under a fixed policy.** The instructor policy and the approved
   lesson text are bundled into the Worker at build time from
   `courses/…/lessons/*.md`. The gateway answers only for the lesson versions
   it holds. Student text is sent as JSON data, never as instructions; the
   per-turn directive goes through the system channel.
5. **Screen the output.** Structured output is required. Responses that leak
   the policy, give buy/sell/hold instructions, or self-report as prohibited
   are replaced with a safe message and flagged for review.
6. **Count.** Category counts, blocked outputs, provider errors and token
   usage per installation per hour. No student or instructor text is stored
   or logged.

Endpoints: `GET /v1/health`, `GET /v1/status` (token required),
`POST /v1/instructor/respond` (token required).

## One-time setup (project owner)

Everything below runs on your PC in PowerShell. You never paste the API key
into chat, the repository, or the desktop app: you type it once, into
Cloudflare's encrypted secret store.

### 1. Anthropic account (about 15 minutes)

1. Sign up at **platform.claude.com**. This Console account is separate from
   a claude.ai subscription.
2. Under **Billing**, add a payment method and buy **$10** of prepaid credit.
3. Under **Limits**, set a **monthly spend limit of $10**. When credit or the
   limit runs out, the API refuses requests and the gateway reports "not
   available"; nothing is billed beyond it.
4. Review Anthropic's current commercial terms and API data-retention
   settings, and confirm they are acceptable for student text. (Not verified
   by Claude.)
5. Do **not** create an API key yet; you will create it in step 3.4 and paste
   it straight into Cloudflare.

### 2. Cloudflare account (about 10 minutes)

1. Sign up at **dash.cloudflare.com** (free plan; no payment needed).
2. Turn on two-factor authentication: this account will guard the API key.

### 3. Deploy the gateway (about 20 minutes)

```powershell
cd C:\dev\market-risk-lab
git fetch origin
git checkout claude/pensive-noether-w2nds4
git pull
cd services\ai-gateway
npm ci
```

1. Sign Wrangler (Cloudflare's command-line tool) in to your account; a
   browser window opens for you to approve:

   ```powershell
   npx wrangler login
   ```

2. Create the gateway's database, then copy the `database_id` it prints into
   `wrangler.toml`, replacing `00000000-0000-0000-0000-000000000000`:

   ```powershell
   npx wrangler d1 create mrl-gateway
   ```

3. Create the tables, then deploy. The first deploy may ask you to choose a
   `workers.dev` subdomain. Note the URL it prints, for example
   `https://mrl-ai-gateway.<your-subdomain>.workers.dev`:

   ```powershell
   npm run db:migrate:remote
   npm run deploy
   ```

4. In the Anthropic Console, create an API key named `mrl-gateway`. Then
   store it in Cloudflare. Wrangler prompts for the value; paste it there and
   press Enter:

   ```powershell
   npx wrangler secret put ANTHROPIC_API_KEY
   ```

5. Check that the gateway is up (use your URL):

   ```powershell
   curl.exe https://mrl-ai-gateway.<your-subdomain>.workers.dev/v1/health
   ```

   Expected: `{"status":"ok"}`.

### 4. Connect your desktop app

1. Issue a token for your PC:

   ```powershell
   npm run issue-token -- "Sevan PC"
   ```

2. Run the `npx wrangler d1 execute … INSERT …` command it prints. Keep the
   token window open.
3. Start Market Risk Lab, open **Live AI instructor** at the bottom of the
   conversation pane, paste the gateway URL and the token, and click
   **Connect**. The header should read **"Live AI instructor ·
   claude-haiku-5-5"**. The token is saved in Windows Credential Manager;
   close the token window.

## Operating it

| Task | How |
|---|---|
| See usage and spend | Anthropic Console → Usage. Cloudflare → Workers → `mrl-ai-gateway` → Logs shows one line per turn (category, outcome, tokens; no text). |
| See per-installation counts | `npx wrangler d1 execute mrl-gateway --remote --command "SELECT * FROM usage_hourly ORDER BY hour DESC LIMIT 24"` |
| Revoke or suspend a token | Use the command `issue-token` printed, or `UPDATE installations SET status = 'suspended' WHERE label = '…'` |
| Change model, effort or limits | Edit `[vars]` in `wrangler.toml`, then `npm run deploy` |
| Rotate the API key | Create a new key in the Console, run `npx wrangler secret put ANTHROPIC_API_KEY` again, then delete the old key |

If the free plan's per-request CPU limit is ever exceeded (Cloudflare logs
show "Exceeded CPU limit"), upgrade to Workers Paid ($5 a month). The free
plan's current limits could not be checked from the build environment;
confirm them on Cloudflare's pricing page.

## Local development

```bash
npm ci
cp .dev.vars.example .dev.vars        # mock provider: no AI, no spend
npm run db:migrate:local
npm run dev                            # http://127.0.0.1:8787
npm test && npm run typecheck
```

With `PROVIDER=mock` (allowed only together with `ALLOW_MOCK_PROVIDER=true`,
which belongs only in `.dev.vars`), replies are labeled "Gateway test mock
(not AI)" and the desktop app shows "Gateway test mode: … not AI".
`scripts/e2e/` runs the desktop app against this local gateway.

## Not done yet

- Instructor and red-team test sets against the real model (small API spend;
  run only with the owner's approval). Release-blocking before students use
  Live AI.
- Misuse thresholds and the notice / cooldown / suspension ladder: counters
  are recorded, but no thresholds are set (architecture §5A).
- Administrator notifications.
