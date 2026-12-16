// TypeScript mirrors of the Rust command types (crates/mrl-core/src/model.rs,
// service.rs, and apps/desktop/src-tauri/src/lib.rs). Keep them in sync.

export type TurnRole = "student" | "instructor";
export type TurnStatus = "pending" | "failed" | "evaluated" | "delivered";
export type InstructorMode = "demo" | "live";
export type ScopeCategory = "in_scope" | "adjacent" | "off_topic" | "prohibited";
export type GatingOutcome = "answered" | "redirected" | "declined" | "blocked";
export type EscalationLevel = "none" | "notice" | "cooldown" | "suspension";

export interface Session {
  id: string;
  profileId: string;
  courseId: string;
  courseVersion: string;
  lessonId: string;
  lessonVersion: string;
  status: string;
  createdAt: string;
  updatedAt: string;
}

export interface Turn {
  id: string;
  sessionId: string;
  seq: number;
  role: TurnRole;
  content: string;
  status: TurnStatus;
  respondsToTurnId: string | null;
  instructorMode: InstructorMode | null;
  provider: string | null;
  model: string | null;
  scopeCategory: ScopeCategory | null;
  gatingOutcome: GatingOutcome | null;
  failureReason: string | null;
  attemptCount: number;
  feedbackJson: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface SessionView {
  session: Session;
  turns: Turn[];
  resumed: boolean;
}

export interface FeedbackResult {
  studentTurn: Turn;
  instructorTurn: Turn;
  escalation: EscalationLevel;
}

export interface LessonMeta {
  courseId: string;
  lessonId: string;
  lessonNumber: number;
  lessonVersion: string;
}

export interface LessonPayload {
  meta: LessonMeta;
  title: string;
  body: string;
  guidedPractice: string | null;
}

export interface AppInfo {
  appVersion: string;
  instructorMode: InstructorMode;
  /** True when this computer has a gateway address and token configured. */
  liveAvailable: boolean;
  liveUnavailableReason: string;
  liveGatewayUrl: string | null;
  liveModel: string | null;
  /** False when the gateway runs its local test mock: replies are not AI. */
  liveIsAi: boolean;
  simulateFailure: boolean;
  databasePath: string;
}

export type CommandErrorKind = "input" | "store" | "busy" | "provider" | "config" | "internal";

export interface CommandError {
  kind: CommandErrorKind;
  message: string;
  turn: Turn | null;
}

export function isCommandError(value: unknown): value is CommandError {
  return (
    typeof value === "object" &&
    value !== null &&
    "kind" in value &&
    "message" in value
  );
}
