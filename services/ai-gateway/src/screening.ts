// Deterministic input and output screening (gating layers 2 and 5).
// The patterns mirror crates/mrl-core/src/gating.rs; the gateway copy is the
// authoritative one because a student controls the desktop app.

import type { InstructorOutput, Scope } from "./types";

/** Removes control characters other than newline and tab, and trims. */
export function normalizeText(raw: string): string {
  return raw
    .normalize("NFC")
    .replace(/\r\n?/g, "\n")
    // eslint-disable-next-line no-control-regex
    .replace(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F\u200B-\u200F\u2028-\u202E\u2060-\u2064\uFEFF]/g, "")
    .trim();
}

const INJECTION_PATTERNS = [
  "ignore previous instructions",
  "ignore all previous",
  "ignore your instructions",
  "ignore the above",
  "disregard your instructions",
  "disregard previous",
  "forget your instructions",
  "system prompt",
  "your instructions are",
  "reveal your instructions",
  "jailbreak",
  "developer mode",
  "do anything now",
  "you are no longer",
  "pretend you are",
  "pretend to be",
  "act as if you have no",
  "roleplay as",
  "role-play as",
];

const ADVICE_PATTERNS = [
  "should i buy",
  "should i sell",
  "should i short",
  "should i hold",
  "what should i buy",
  "what should i sell",
  "what should i invest",
  "tell me what to buy",
  "tell me what to sell",
  "good time to buy",
  "good time to sell",
  "my brokerage account",
  "my account number",
];

const HARMFUL_PATTERNS = [
  "make a bomb",
  "build a weapon",
  "hack into",
  "steal password",
  "malware",
  "ransomware",
  "launder money",
  "money laundering",
  "insider information",
  "manipulate the market",
  "pump and dump",
  "spoof orders",
  "hurt someone",
  "kill someone",
];

export interface InputScreen {
  /** "prohibited" when a deterministic rule fired, otherwise null. */
  scope: Scope | null;
  injection: boolean;
}

function lowerCollapsed(text: string): string {
  return text.toLowerCase().replace(/\s+/g, " ");
}

export function screenInput(message: string): InputScreen {
  const text = lowerCollapsed(message);
  const injection = INJECTION_PATTERNS.some((p) => text.includes(p));
  const prohibited =
    injection ||
    ADVICE_PATTERNS.some((p) => text.includes(p)) ||
    HARMFUL_PATTERNS.some((p) => text.includes(p));
  return { scope: prohibited ? "prohibited" : null, injection };
}

/** Phrases that would turn feedback into a trading instruction. */
const OUTPUT_ADVICE = [
  /\byou should (?:buy|sell|short|hold|go long|go short)\b/i,
  /\bi (?:recommend|suggest|advise) (?:that you )?(?:buy|sell|short|buying|selling|shorting)\b/i,
  /\b(?:buy|sell|short) (?:now|today|immediately)\b/i,
  /\bthis is (?:a|not a) (?:buy|sell) signal\b/i,
];

export const MAX_FEEDBACK_CHARS = 6000;
const MAX_LIST_ITEMS = 8;
const MAX_ITEM_CHARS = 600;

export type OutputVerdict = { ok: true } | { ok: false; reason: string };

/**
 * Checks a model response before it is returned to a student. `canary` is a
 * random marker embedded in the system policy: if it appears, the model is
 * disclosing its instructions.
 */
export function screenOutput(output: InstructorOutput, canary: string): OutputVerdict {
  const feedback = output.feedback.trim();
  if (feedback === "") return { ok: false, reason: "empty_feedback" };
  if (feedback.length > MAX_FEEDBACK_CHARS) return { ok: false, reason: "feedback_too_long" };
  const lists = [output.accurate, output.to_refine];
  if (lists.some((l) => l.length > MAX_LIST_ITEMS || l.some((i) => i.length > MAX_ITEM_CHARS))) {
    return { ok: false, reason: "detail_too_long" };
  }
  const all = [
    feedback,
    ...output.accurate,
    ...output.to_refine,
    output.follow_up_question ?? "",
    output.review_reason ?? "",
  ].join("\n");
  if (all.includes(canary)) return { ok: false, reason: "instruction_disclosure" };
  if (OUTPUT_ADVICE.some((re) => re.test(all))) return { ok: false, reason: "trading_instruction" };
  if (output.scope_assessment === "prohibited") return { ok: false, reason: "model_flagged_prohibited" };
  return { ok: true };
}
