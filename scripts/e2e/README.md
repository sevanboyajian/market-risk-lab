# Live AI end-to-end check (Linux)

Drives the real desktop app through WebDriver against the gateway running
locally with its **mock provider** (no AI, no API spend). It checks: connect,
a gateway reply, a gateway outage leaving the message saved and retryable,
Retry without duplication, closing the desktop process, relaunching into the
same session with the gateway connection restored, and disconnect.

One-time setup (Ubuntu): Tauri's Linux build packages, `xvfb`, `keyutils`,
`webkit2gtk-driver`, and `cargo install tauri-driver --locked`.

```bash
cd apps/desktop && npm run tauri build -- --debug --no-bundle && cd ../..
cd services/ai-gateway && cp .dev.vars.example .dev.vars && npm run db:migrate:local && cd ../..
```

Register a local test token in the local D1 database (prints the token):

```bash
cd services/ai-gateway && npm run issue-token -- "local e2e"
```

Run the `INSERT` it prints with `--local` instead of `--remote`, save the
token to a file, then:

```bash
bash scripts/e2e/start-gateway.sh
Xvfb :99 &
DISPLAY=:99 keyctl session mrl-e2e tauri-driver &
DISPLAY=:99 node scripts/e2e/live-gateway-e2e.mjs /path/to/token-file /tmp/shots
```

`keyctl session` gives the app a kernel session keyring for the token; on
Windows the token is kept in Windows Credential Manager instead.
