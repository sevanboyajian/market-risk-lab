// Anthropic Claude adapter for the provider-neutral InstructorModel interface.

import Anthropic from "@anthropic-ai/sdk";
import { zodOutputFormat } from "@anthropic-ai/sdk/helpers/zod";
import type { ZodType } from "zod/v4";
import {
  ProviderUnavailableError,
  type ClassifyResult,
  type InstructorModel,
  type ModelCall,
  type RespondResult,
  type Usage,
} from "./provider";
import { ClassificationSchema, InstructorOutputSchema } from "./types";

function usageOf(message: { usage?: { input_tokens?: number | null; output_tokens?: number | null; cache_read_input_tokens?: number | null; cache_creation_input_tokens?: number | null } }): Usage {
  const u = message.usage;
  return {
    inputTokens: (u?.input_tokens ?? 0) + (u?.cache_read_input_tokens ?? 0) + (u?.cache_creation_input_tokens ?? 0),
    outputTokens: u?.output_tokens ?? 0,
  };
}

export class AnthropicInstructorModel implements InstructorModel {
  readonly provider = "anthropic";
  readonly live = true;
  private readonly client: Anthropic;

  constructor(apiKey: string, timeoutMs: number) {
    // One SDK retry for transient errors; the desktop app offers Retry beyond that.
    this.client = new Anthropic({ apiKey, timeout: timeoutMs, maxRetries: 1 });
  }

  private async call<T>(call: ModelCall, schema: ZodType<T>) {
    const messages: Anthropic.MessageParam[] = [{ role: "user", content: call.data }];
    if (call.directive) {
      // Mid-conversation system message: the operator channel student text cannot imitate.
      messages.push({ role: "system", content: call.directive });
    }
    try {
      return await this.client.messages.parse({
        model: call.model,
        max_tokens: call.maxTokens,
        system: [{ type: "text", text: call.system, cache_control: { type: "ephemeral" } }],
        messages,
        output_config: { effort: call.effort, format: zodOutputFormat(schema) },
      });
    } catch (error) {
      throw mapError(error);
    }
  }

  async classify(call: ModelCall): Promise<ClassifyResult> {
    const message = await this.call(call, ClassificationSchema);
    const usage = usageOf(message);
    if (message.stop_reason === "refusal") return { kind: "refused", usage };
    const parsed = message.parsed_output;
    if (message.stop_reason !== "end_turn" || !parsed) {
      throw new ProviderUnavailableError(`classifier stopped early (${message.stop_reason})`, true);
    }
    return { kind: "ok", category: parsed.category, injectionAttempt: parsed.injection_attempt, usage };
  }

  async respond(call: ModelCall): Promise<RespondResult> {
    const message = await this.call(call, InstructorOutputSchema);
    const usage = usageOf(message);
    if (message.stop_reason === "refusal") return { kind: "refused", usage };
    if (message.stop_reason === "max_tokens") {
      throw new ProviderUnavailableError("instructor response was cut off at the token limit", true);
    }
    const parsed = message.parsed_output;
    if (!parsed) return { kind: "invalid", reason: "no_structured_output", usage };
    return { kind: "ok", output: parsed, usage };
  }
}

function mapError(error: unknown): ProviderUnavailableError {
  if (error instanceof Anthropic.APIConnectionTimeoutError) {
    return new ProviderUnavailableError("provider timed out", true);
  }
  if (error instanceof Anthropic.APIConnectionError) {
    return new ProviderUnavailableError("provider connection failed", true);
  }
  if (error instanceof Anthropic.RateLimitError) {
    return new ProviderUnavailableError("provider rate limit reached", true);
  }
  if (error instanceof Anthropic.AuthenticationError || error instanceof Anthropic.PermissionDeniedError) {
    return new ProviderUnavailableError("provider credentials rejected", false);
  }
  if (error instanceof Anthropic.BadRequestError) {
    // Includes an exhausted credit balance or spend limit, and invalid configuration.
    return new ProviderUnavailableError(`provider rejected the request (${error.status})`, false);
  }
  if (error instanceof Anthropic.APIError) {
    return new ProviderUnavailableError(`provider error (${error.status ?? "unknown"})`, true);
  }
  if (error instanceof Anthropic.AnthropicError) {
    // e.g. structured output failed to parse.
    return new ProviderUnavailableError("provider returned an unreadable response", true);
  }
  return new ProviderUnavailableError("unexpected provider failure", true);
}
