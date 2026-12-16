// Gateway configuration. Model names, effort levels, and limits are
// configuration (wrangler.toml [vars]), never hard-coded in the handler.

export type Effort = "low" | "medium" | "high" | "xhigh" | "max";

export interface Env {
  DB: D1Database;
  /** Secret, set with `wrangler secret put ANTHROPIC_API_KEY`. */
  ANTHROPIC_API_KEY?: string;
  PROVIDER?: string;
  /** Must be "true" for PROVIDER=mock; only ever set in local .dev.vars. */
  ALLOW_MOCK_PROVIDER?: string;
  INSTRUCTOR_MODEL?: string;
  CLASSIFIER_MODEL?: string;
  INSTRUCTOR_EFFORT?: string;
  CLASSIFIER_EFFORT?: string;
  INSTRUCTOR_MAX_TOKENS?: string;
  CLASSIFIER_MAX_TOKENS?: string;
  PROVIDER_TIMEOUT_MS?: string;
  HOURLY_LIMIT_PER_INSTALL?: string;
  DAILY_LIMIT_PER_INSTALL?: string;
  GLOBAL_DAILY_LIMIT?: string;
}

export interface GatewayConfig {
  provider: "anthropic" | "mock";
  instructorModel: string;
  classifierModel: string;
  instructorEffort: Effort;
  classifierEffort: Effort;
  instructorMaxTokens: number;
  classifierMaxTokens: number;
  providerTimeoutMs: number;
  hourlyLimitPerInstall: number;
  dailyLimitPerInstall: number;
  globalDailyLimit: number;
}

export class ConfigError extends Error {}

const EFFORTS: readonly Effort[] = ["low", "medium", "high", "xhigh", "max"];

function int(name: string, raw: string | undefined, fallback: number, min: number, max: number): number {
  if (raw === undefined || raw.trim() === "") return fallback;
  const value = Number(raw);
  if (!Number.isInteger(value) || value < min || value > max) {
    throw new ConfigError(`${name} must be an integer from ${min} to ${max}`);
  }
  return value;
}

function effort(name: string, raw: string | undefined, fallback: Effort): Effort {
  if (raw === undefined || raw.trim() === "") return fallback;
  const value = raw.trim() as Effort;
  if (!EFFORTS.includes(value)) throw new ConfigError(`${name} must be one of ${EFFORTS.join(", ")}`);
  return value;
}

function model(name: string, raw: string | undefined): string {
  const value = raw?.trim() ?? "";
  if (!/^[a-z0-9][a-z0-9.\-]{2,80}$/.test(value)) {
    throw new ConfigError(`${name} must be set to a model id`);
  }
  return value;
}

export function loadConfig(env: Env): GatewayConfig {
  const provider = (env.PROVIDER ?? "anthropic").trim();
  if (provider !== "anthropic" && provider !== "mock") {
    throw new ConfigError("PROVIDER must be 'anthropic' or 'mock'");
  }
  if (provider === "mock" && env.ALLOW_MOCK_PROVIDER !== "true") {
    throw new ConfigError("PROVIDER=mock requires ALLOW_MOCK_PROVIDER=true (local testing only)");
  }
  return {
    provider,
    instructorModel: provider === "mock" ? "mock" : model("INSTRUCTOR_MODEL", env.INSTRUCTOR_MODEL),
    classifierModel: provider === "mock" ? "mock" : model("CLASSIFIER_MODEL", env.CLASSIFIER_MODEL),
    instructorEffort: effort("INSTRUCTOR_EFFORT", env.INSTRUCTOR_EFFORT, "medium"),
    classifierEffort: effort("CLASSIFIER_EFFORT", env.CLASSIFIER_EFFORT, "low"),
    instructorMaxTokens: int("INSTRUCTOR_MAX_TOKENS", env.INSTRUCTOR_MAX_TOKENS, 4000, 256, 32000),
    classifierMaxTokens: int("CLASSIFIER_MAX_TOKENS", env.CLASSIFIER_MAX_TOKENS, 1024, 128, 8000),
    providerTimeoutMs: int("PROVIDER_TIMEOUT_MS", env.PROVIDER_TIMEOUT_MS, 45000, 5000, 120000),
    hourlyLimitPerInstall: int("HOURLY_LIMIT_PER_INSTALL", env.HOURLY_LIMIT_PER_INSTALL, 40, 1, 10000),
    dailyLimitPerInstall: int("DAILY_LIMIT_PER_INSTALL", env.DAILY_LIMIT_PER_INSTALL, 200, 1, 100000),
    globalDailyLimit: int("GLOBAL_DAILY_LIMIT", env.GLOBAL_DAILY_LIMIT, 500, 1, 1000000),
  };
}
