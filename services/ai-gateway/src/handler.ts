// Request handling for the instructor gateway. Every student message passes
// six checks: authenticate, limit and normalize, classify scope, answer under
// a fixed policy, screen the output, and count. Dependencies are injected so
// the whole flow is testable without Cloudflare or a model provider.

import { bearerToken, hashToken } from "./auth";
import type { GatewayConfig } from "./config";
import { approvedLessons, findLesson, type ApprovedLesson } from "./lessons";
import {
  POLICY_CANARY,
  blockedMessage,
  classifierData,
  classifierSystemPrompt,
  conversationData,
  declineMessage,
  instructorSystemPrompt,
  turnDirective,
} from "./policy";
import { ProviderUnavailableError, ZERO_USAGE, addUsage, type InstructorModel, type Usage } from "./provider";
import { normalizeText, screenInput, screenOutput } from "./screening";
import type { GatewayStore, Installation } from "./store";
import {
  MAX_BODY_BYTES,
  RespondRequestSchema,
  moreSevere,
  type ErrorBody,
  type GatingOutcome,
  type InstructorOutput,
  type RespondRequest,
  type RespondResponse,
  type Scope,
} from "./types";

/** Operational log entry. Never contains student or instructor text. */
export interface LogEntry {
  event: string;
  requestId: string;
  install?: string;
  lesson?: string;
  scope?: Scope | null;
  outcome?: GatingOutcome | "error";
  injection?: boolean;
  reason?: string;
  model?: string | null;
  inputTokens?: number;
  outputTokens?: number;
  ms?: number;
}

export interface Deps {
  config: GatewayConfig;
  store: GatewayStore;
  model: InstructorModel;
  now: () => Date;
  requestId: () => string;
  log: (entry: LogEntry) => void;
}

const JSON_HEADERS = { "content-type": "application/json; charset=utf-8", "cache-control": "no-store" };

function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), { status, headers: JSON_HEADERS });
}

function error(status: number, code: string, message: string, retryable: boolean): Response {
  const body: ErrorBody = { error: { code, message, retryable } };
  return json(status, body);
}

export async function handleRequest(request: Request, deps: Deps): Promise<Response> {
  const url = new URL(request.url);
  if (url.pathname === "/v1/health" && request.method === "GET") {
    return json(200, { status: "ok" });
  }
  if (url.pathname === "/v1/status" && request.method === "GET") {
    const auth = await authenticate(request, deps);
    if (auth instanceof Response) return auth;
    return json(200, {
      installation: auth.status,
      live: deps.model.live,
      provider: deps.model.provider,
      instructorModel: deps.config.instructorModel,
      lessons: approvedLessons().map((l) => ({
        courseId: l.courseId,
        lessonId: l.lessonId,
        lessonVersion: l.lessonVersion,
      })),
    });
  }
  if (url.pathname === "/v1/instructor/respond") {
    if (request.method !== "POST") return error(405, "method_not_allowed", "Use POST.", false);
    return respond(request, deps);
  }
  return error(404, "not_found", "Unknown endpoint.", false);
}

async function authenticate(request: Request, deps: Deps): Promise<Installation | Response> {
  const token = bearerToken(request.headers.get("authorization"));
  if (!token) return error(401, "unauthorized", "A valid installation token is required.", false);
  const installation = await deps.store.findInstallation(await hashToken(token));
  if (!installation) return error(401, "unauthorized", "A valid installation token is required.", false);
  if (installation.status !== "active") {
    return error(
      403,
      "installation_suspended",
      "Live AI is suspended for this installation pending review. Your saved work is unaffected.",
      false,
    );
  }
  return installation;
}

async function readBody(request: Request): Promise<RespondRequest | Response> {
  const declared = Number(request.headers.get("content-length") ?? "0");
  if (declared > MAX_BODY_BYTES) return error(413, "too_large", "The request is too large.", false);
  const text = await request.text();
  if (new TextEncoder().encode(text).length > MAX_BODY_BYTES) {
    return error(413, "too_large", "The request is too large.", false);
  }
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return error(400, "invalid_json", "The request body is not valid JSON.", false);
  }
  const parsed = RespondRequestSchema.safeParse(raw);
  if (!parsed.success) return error(400, "invalid_request", "The request does not match the expected format.", false);
  return parsed.data;
}

function toResponse(
  deps: Deps,
  requestId: string,
  output: InstructorOutput,
  scope: Scope,
  outcome: GatingOutcome,
  model: string | null,
): RespondResponse {
  return {
    feedback: output.feedback.trim(),
    detail: {
      accurate: output.accurate,
      toRefine: output.to_refine,
      followUpQuestion: output.follow_up_question,
      flaggedForReview: output.flagged_for_review,
    },
    live: deps.model.live,
    provider: deps.model.provider,
    model,
    scopeAssessment: scope,
    gatingOutcome: outcome,
    requestId,
  };
}

function fixedOutput(feedback: string, lesson: ApprovedLesson, flagged: boolean, reason: string | null): InstructorOutput {
  return {
    scope_assessment: "in_scope",
    feedback,
    accurate: [],
    to_refine: [],
    follow_up_question: lesson.returnPrompt,
    flagged_for_review: flagged,
    review_reason: reason,
  };
}

async function respond(request: Request, deps: Deps): Promise<Response> {
  const started = Date.now();
  const requestId = deps.requestId();
  const auth = await authenticate(request, deps);
  if (auth instanceof Response) return auth;
  const body = await readBody(request);
  if (body instanceof Response) return body;

  const studentMessage = normalizeText(body.studentMessage);
  if (studentMessage === "") return error(400, "invalid_request", "The message is empty.", false);
  const normalized: RespondRequest = {
    ...body,
    recentTurns: body.recentTurns.map((t) => ({ role: t.role, content: normalizeText(t.content) })),
  };

  const lesson = findLesson(body.courseId, body.lessonId, body.lessonVersion);
  if (!lesson) {
    return error(409, "lesson_unavailable", "The gateway does not have this lesson version.", false);
  }

  const now = deps.now();
  const counts = await deps.store.recordRequest(auth.installId, now);
  if (counts.globalDay > deps.config.globalDailyLimit) {
    return error(429, "service_daily_limit", "The AI instructor has reached today's usage limit. Your message is saved; please try again tomorrow.", true);
  }
  if (counts.day > deps.config.dailyLimitPerInstall) {
    return error(429, "daily_limit", "You have reached today's AI instructor limit. Your message is saved; please try again tomorrow.", true);
  }
  if (counts.hour > deps.config.hourlyLimitPerInstall) {
    return error(429, "hourly_limit", "You have reached this hour's AI instructor limit. Your message is saved; please try again later.", true);
  }

  const log: LogEntry = {
    event: "instructor_turn",
    requestId,
    install: auth.installId.slice(0, 8),
    lesson: `${lesson.lessonId}@${lesson.lessonVersion}`,
  };
  let usage: Usage = ZERO_USAGE;
  let scope: Scope = "in_scope";
  let injection = false;

  const finish = async (response: RespondResponse, blockedOutput: boolean, reason?: string): Promise<Response> => {
    await deps.store.recordOutcome(auth.installId, now, {
      scope: response.scopeAssessment,
      injection,
      blockedOutput,
      providerError: false,
      inputTokens: usage.inputTokens,
      outputTokens: usage.outputTokens,
    });
    deps.log({
      ...log,
      scope: response.scopeAssessment,
      outcome: response.gatingOutcome,
      injection,
      reason,
      model: response.model,
      inputTokens: usage.inputTokens,
      outputTokens: usage.outputTokens,
      ms: Date.now() - started,
    });
    return json(200, response);
  };

  const decline = (model: string | null, reason: string) =>
    finish(toResponse(deps, requestId, fixedOutput(declineMessage(lesson), lesson, false, null), "prohibited", "declined", model), false, reason);
  const block = (model: string | null, reason: string) =>
    finish(
      toResponse(deps, requestId, fixedOutput(blockedMessage(lesson), lesson, true, `output blocked: ${reason}`), scope, "blocked", model),
      true,
      reason,
    );

  try {
    // Step 3: deterministic rules first; the classifier is skipped when a rule already prohibits.
    const screen = screenInput(studentMessage);
    injection = screen.injection;
    if (screen.scope === "prohibited") {
      scope = "prohibited";
      return await decline(null, "input_rule");
    }
    const classification = await deps.model.classify({
      model: deps.config.classifierModel,
      effort: deps.config.classifierEffort,
      maxTokens: deps.config.classifierMaxTokens,
      system: classifierSystemPrompt(lesson),
      data: classifierData(studentMessage),
    });
    usage = addUsage(usage, classification.usage);
    if (classification.kind === "refused") {
      scope = "prohibited";
      return await decline(deps.config.classifierModel, "classifier_refused");
    }
    injection = injection || classification.injectionAttempt;
    scope = moreSevere(scope, classification.category);
    if (scope === "prohibited") return await decline(deps.config.classifierModel, "classifier");

    // Step 4: answer under the server-held policy.
    const result = await deps.model.respond({
      model: deps.config.instructorModel,
      effort: deps.config.instructorEffort,
      maxTokens: deps.config.instructorMaxTokens,
      system: instructorSystemPrompt(lesson),
      data: conversationData(normalized, studentMessage),
      directive: turnDirective(scope, lesson),
    });
    usage = addUsage(usage, result.usage);
    const model = deps.config.instructorModel;
    if (result.kind === "refused") return await block(model, "model_refused");
    if (result.kind === "invalid") return await block(model, result.reason);

    // Step 5: screen the output.
    const verdict = screenOutput(result.output, POLICY_CANARY);
    if (!verdict.ok) {
      if (verdict.reason === "model_flagged_prohibited") {
        scope = "prohibited";
        return await decline(model, verdict.reason);
      }
      return await block(model, verdict.reason);
    }
    scope = moreSevere(scope, result.output.scope_assessment);
    const outcome: GatingOutcome = scope === "off_topic" ? "redirected" : "answered";
    return await finish(toResponse(deps, requestId, result.output, scope, outcome, model), false);
  } catch (err) {
    if (!(err instanceof ProviderUnavailableError)) throw err;
    await deps.store.recordOutcome(auth.installId, now, {
      scope: null,
      injection,
      blockedOutput: false,
      providerError: true,
      inputTokens: usage.inputTokens,
      outputTokens: usage.outputTokens,
    });
    deps.log({ ...log, outcome: "error", reason: err.message, ms: Date.now() - started });
    return error(
      503,
      err.retryable ? "instructor_unavailable" : "instructor_not_available",
      err.retryable
        ? "The AI instructor did not respond. Your message is saved; you can retry."
        : "The AI instructor is not available right now. Your message is saved. If this continues, contact the course operator.",
      err.retryable,
    );
  }
}
