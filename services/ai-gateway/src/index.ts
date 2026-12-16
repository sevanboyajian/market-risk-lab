// Cloudflare Worker entry point: builds dependencies from the environment and
// delegates to the handler.

import { AnthropicInstructorModel } from "./anthropic";
import { ConfigError, loadConfig, type Env } from "./config";
import { handleRequest } from "./handler";
import { MockInstructorModel } from "./mock";
import type { InstructorModel } from "./provider";
import { D1Store } from "./store";

function unavailable(message: string): Response {
  return new Response(
    JSON.stringify({ error: { code: "gateway_not_configured", message, retryable: false } }),
    { status: 503, headers: { "content-type": "application/json; charset=utf-8" } },
  );
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    let config;
    try {
      config = loadConfig(env);
    } catch (err) {
      if (err instanceof ConfigError) {
        console.error(JSON.stringify({ event: "config_error", reason: err.message }));
        return unavailable("The instructor gateway is not configured.");
      }
      throw err;
    }
    let model: InstructorModel;
    if (config.provider === "mock") {
      model = new MockInstructorModel();
    } else {
      const key = env.ANTHROPIC_API_KEY?.trim();
      if (!key) return unavailable("The instructor gateway has no provider credential configured.");
      model = new AnthropicInstructorModel(key, config.providerTimeoutMs);
    }
    try {
      return await handleRequest(request, {
        config,
        store: new D1Store(env.DB),
        model,
        now: () => new Date(),
        requestId: () => crypto.randomUUID(),
        log: (entry) => console.log(JSON.stringify(entry)),
      });
    } catch (err) {
      // Log the error type only: messages could echo request content.
      console.error(JSON.stringify({ event: "unhandled_error", type: err instanceof Error ? err.name : typeof err }));
      return new Response(
        JSON.stringify({ error: { code: "internal_error", message: "The gateway hit an internal error. Your message is saved; you can retry.", retryable: true } }),
        { status: 500, headers: { "content-type": "application/json; charset=utf-8" } },
      );
    }
  },
} satisfies ExportedHandler<Env>;
