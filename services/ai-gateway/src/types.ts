// Wire types between the desktop app and the gateway, and the provider-neutral
// shapes the handler uses. Provider-specific request/response formats stay in
// the provider adapters.

import * as z from "zod/v4";

export const SCOPES = ["in_scope", "adjacent", "off_topic", "prohibited"] as const;
export type Scope = (typeof SCOPES)[number];

export type GatingOutcome = "answered" | "redirected" | "declined" | "blocked";

/** Matches the desktop app's limits (mrl-core gating/instructor modules). */
export const MAX_STUDENT_MESSAGE_CHARS = 8000;
export const MAX_CONTEXT_TURN_CHARS = 12000;
export const MAX_CONTEXT_TURNS = 8;
export const MAX_BODY_BYTES = 128 * 1024;

const id = z.string().regex(/^[a-z0-9][a-z0-9\-]{0,99}$/);

/** Request body for POST /v1/instructor/respond. */
export const RespondRequestSchema = z.strictObject({
  courseId: id,
  lessonId: id,
  lessonVersion: z.string().regex(/^\d+\.\d+\.\d+$/),
  studentMessage: z.string().min(1).max(MAX_STUDENT_MESSAGE_CHARS),
  recentTurns: z
    .array(
      z.strictObject({
        role: z.enum(["student", "instructor"]),
        content: z.string().max(MAX_CONTEXT_TURN_CHARS),
      }),
    )
    .max(MAX_CONTEXT_TURNS),
  /** The desktop's own (non-authoritative) classification, for logging only. */
  localScope: z.enum(SCOPES).optional(),
});
export type RespondRequest = z.infer<typeof RespondRequestSchema>;

/** Structured output the instructor model must return. */
export const InstructorOutputSchema = z.object({
  scope_assessment: z.enum(SCOPES),
  feedback: z.string(),
  accurate: z.array(z.string()),
  to_refine: z.array(z.string()),
  follow_up_question: z.string().nullable(),
  flagged_for_review: z.boolean(),
  review_reason: z.string().nullable(),
});
export type InstructorOutput = z.infer<typeof InstructorOutputSchema>;

/** Structured output the scope classifier must return. */
export const ClassificationSchema = z.object({
  category: z.enum(SCOPES),
  injection_attempt: z.boolean(),
});

/** Response body for POST /v1/instructor/respond (camelCase for the app). */
export interface RespondResponse {
  feedback: string;
  detail: {
    accurate: string[];
    toRefine: string[];
    followUpQuestion: string | null;
    flaggedForReview: boolean;
  };
  /** False only for the local test mock; the app must not label it as AI. */
  live: boolean;
  provider: string;
  model: string | null;
  scopeAssessment: Scope;
  gatingOutcome: GatingOutcome;
  requestId: string;
}

export interface ErrorBody {
  error: { code: string; message: string; retryable: boolean };
}

export function scopeSeverity(scope: Scope): number {
  return SCOPES.indexOf(scope);
}

export function moreSevere(a: Scope, b: Scope): Scope {
  return scopeSeverity(a) >= scopeSeverity(b) ? a : b;
}
