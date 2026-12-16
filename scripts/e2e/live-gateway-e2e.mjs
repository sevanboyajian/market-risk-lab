// End-to-end check of the Live AI path on Linux: the real desktop process
// talks to the local Worker gateway (mock provider, no API spend), survives a
// gateway outage with Retry, and is closed and relaunched.
//
// Prerequisites and usage: see scripts/e2e/README.md.
//   node scripts/e2e/live-gateway-e2e.mjs <token-file> <screenshot-dir>
import { execSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";

const APP = process.env.MRL_APP ?? new URL("../../target/debug/market-risk-lab-desktop", import.meta.url).pathname;
const GATEWAY = "http://127.0.0.1:8787";
const TOKEN = readFileSync(process.argv[2], "utf8").trim();
const SHOTS = process.argv[3];
const WD = "http://127.0.0.1:4444";

async function wd(method, path, body) {
  const res = await fetch(WD + path, {
    method,
    headers: { "content-type": "application/json" },
    body: body ? JSON.stringify(body) : undefined,
  });
  const json = await res.json();
  if (json.value && json.value.error) throw new Error(`${method} ${path}: ${json.value.message}`);
  return json.value;
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let sid;
const el = async (css) => (await wd("POST", `/session/${sid}/element`, { using: "css selector", value: css }))["element-6066-11e4-a52e-4f735466cecf"];
const els = async (css) => (await wd("POST", `/session/${sid}/elements`, { using: "css selector", value: css })).map((e) => e["element-6066-11e4-a52e-4f735466cecf"]);
const text = async (id) => wd("GET", `/session/${sid}/element/${id}/text`);
const click = async (id) => wd("POST", `/session/${sid}/element/${id}/click`, {});
const type = async (id, t) => wd("POST", `/session/${sid}/element/${id}/value`, { text: t });
const pageText = async () => text(await el("body"));
async function waitFor(fn, label, ms = 20000) {
  const end = Date.now() + ms;
  let last;
  while (Date.now() < end) {
    try {
      last = await fn();
      if (last) return last;
    } catch (e) {
      last = e.message;
    }
    await sleep(300);
  }
  throw new Error(`timeout waiting for ${label}; last=${String(last).slice(0, 300)}`);
}
async function shot(name) {
  const b64 = await wd("GET", `/session/${sid}/screenshot`);
  writeFileSync(`${SHOTS}/${name}.png`, Buffer.from(b64, "base64"));
}
const appRunning = () => {
  try {
    return execSync(`pgrep -f "^${APP}"`).toString().trim().length > 0;
  } catch {
    return false;
  }
};

async function launch() {
  sid = (await wd("POST", "/session", { capabilities: { alwaysMatch: { "tauri:options": { application: APP } } } })).sessionId;
  await waitFor(async () => (await pageText()).includes("Market Risk Lab"), "app loaded");
}
async function close() {
  await wd("DELETE", `/session/${sid}`);
  await waitFor(async () => !appRunning(), "app process exit", 15000);
}
async function sendMessage(message) {
  await type(await el("#draft"), message);
  await click(await el("form.composer button[type=submit]"));
}

const results = [];
const check = (name, ok, detail = "") => {
  results.push({ name, ok, detail });
  console.log(`${ok ? "PASS" : "FAIL"} ${name}${detail ? ` — ${detail}` : ""}`);
};

// ---- Launch 1: connect and converse ----
await launch();
check("starts in Demo mode", (await text(await el("[data-testid=mode-badge]"))).includes("Demo / Mock instructor"));
await click(await el("details.live-controls summary"));
await type(await el("details.live-controls input[type=url]"), GATEWAY);
await type(await el("details.live-controls input[type=password]"), TOKEN);
await click(await el("details.live-controls button[type=submit]"));
await waitFor(async () => (await els(".live-message")).length > 0, "connect result");
console.log("connect message:", await text(await el(".live-message")));
const badge = await waitFor(async () => {
  const t = await text(await el("[data-testid=mode-badge]"));
  return t.includes("Gateway test mode") ? t : null;
}, "gateway mode badge");
check("connect switches to gateway mode, labeled not AI", badge.includes("not AI"), badge);

await sendMessage("The VIX moving from 19 to 23 says expected volatility rose, not which way the market goes.");
await waitFor(async () => (await pageText()).includes("Gateway test mock (not AI)"), "gateway reply");
check("gateway reply shown for first message", true);
const sessionBar1 = await text(await el("[data-testid=session-bar]"));
await shot("1-connected-conversation");

// ---- Failure and retry: stop the gateway mid-session ----
execSync("pkill -f '[w]rangler.*dev' || true; pkill -f '[w]orkerd' || true; sleep 2");
await sendMessage("Should this make me more cautious about my reading of the S&P drop?");
await waitFor(async () => (await pageText()).includes("feedback not received"), "failed turn");
check("unreachable gateway leaves message saved and retryable", (await els("button.retry")).length === 1);
await shot("2-gateway-down-retry");
execSync(`bash ${new URL("./start-gateway.sh", import.meta.url).pathname}`);
await click(await el("button.retry"));
await waitFor(async () => (await els("button.retry")).length === 0 && (await pageText()).split("Gateway test mock (not AI)").length === 3, "retry success");
check("retry after gateway returns delivers feedback without duplicating", (await els("[data-role=student]")).length === 2);

const turns1 = (await els("[data-testid=turn]")).length;
await close();
check("desktop process exited", !appRunning());

// ---- Launch 2: relaunch, same session, same mode ----
await launch();
const sessionBar2 = await waitFor(async () => {
  const t = await text(await el("[data-testid=session-bar]"));
  return t.includes("Resumed") ? t : null;
}, "resumed session");
const id1 = sessionBar1.match(/[0-9a-f-]{36}/)?.[0];
const id2 = sessionBar2.match(/[0-9a-f-]{36}/)?.[0];
check("relaunch resumes the same session", id1 === id2, `${id1} vs ${id2}`);
check("all turns restored in order", (await els("[data-testid=turn]")).length === turns1, `${turns1} turns`);
const badge2 = await text(await el("[data-testid=mode-badge]"));
check("gateway mode and token restored after relaunch", badge2.includes("Gateway test mode"), badge2);
await sendMessage("I'm not sure what the 30-day horizon adds here.");
await waitFor(async () => (await pageText()).split("Gateway test mock (not AI)").length === 4, "reply after relaunch");
check("conversation continues through the gateway after relaunch", true);
await shot("3-after-relaunch");

// ---- Disconnect removes the token ----
await click(await el("details.live-controls summary"));
const buttons = await els("details.live-controls button");
for (const b of buttons) if ((await text(b)).includes("Disconnect")) await click(b);
await waitFor(async () => (await text(await el("[data-testid=mode-badge]"))).includes("Demo / Mock"), "back to demo");
check("disconnect returns to Demo", true);
await close();

console.log(JSON.stringify({ passed: results.filter((r) => r.ok).length, failed: results.filter((r) => !r.ok).length }));
process.exit(results.every((r) => r.ok) ? 0 : 1);
