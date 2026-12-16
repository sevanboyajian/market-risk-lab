// Provider-neutral model interface. The handler depends only on these types;
// each adapter maps them to one provider's API.

import type { Effort } from "./config";
import type { InstructorOutput, Scope } from "./types";

export interface Usage {
  inputTokens: number;
  outputTokens: number;
}

export interface ModelCall {
  model: string;
  effort: Effort;
  maxTokens: number;
  /** Stable, cacheable instructions. */
  system: string;
  /** Student-authored data, sent as the user turn. */
  data: string;
  /** Optional per-turn operator directive (system channel, not user text). */
  directive?: string;
}

export type ClassifyResult =
  | { kind: "ok"; category: Scope; injectionAttempt: boolean; usage: Usage }
  | { kind: "refused"; usage: Usage };

export type RespondResult =
  | { kind: "ok"; output: InstructorOutput; usage: Usage }
  | { kind: "refused"; usage: Usage }
  | { kind: "invalid"; reason: string; usage: Usage };

/** The provider could not produce a response; the request may be retried. */
export class ProviderUnavailableError extends Error {
  constructor(
    message: string,
    readonly retryable: boolean,
  ) {
    super(message);
  }
}

export interface InstructorModel {
  /** Provider name recorded with each turn, e.g. "anthropic". */
  readonly provider: string;
  /** False only for the local test mock. */
  readonly live: boolean;
  classify(call: ModelCall): Promise<ClassifyResult>;
  respond(call: ModelCall): Promise<RespondResult>;
}

export const ZERO_USAGE: Usage = { inputTokens: 0, outputTokens: 0 };

export function addUsage(a: Usage, b: Usage): Usage {
  return { inputTokens: a.inputTokens + b.inputTokens, outputTokens: a.outputTokens + b.outputTokens };
}
