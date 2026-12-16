// Typed wrappers around the Tauri command boundary. The UI never touches the
// database or filesystem directly.
import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, FeedbackResult, LessonPayload, SessionView, Turn } from "./types";

export interface Api {
  appInfo(): Promise<AppInfo>;
  getLesson(): Promise<LessonPayload>;
  openSession(): Promise<SessionView>;
  submitTurn(sessionId: string, text: string): Promise<Turn>;
  requestFeedback(turnId: string): Promise<FeedbackResult>;
  setSimulateFailure(on: boolean): Promise<boolean>;
}

export const tauriApi: Api = {
  appInfo: () => invoke("app_info"),
  getLesson: () => invoke("get_lesson"),
  openSession: () => invoke("open_session"),
  submitTurn: (sessionId, text) => invoke("submit_turn", { sessionId, text }),
  requestFeedback: (turnId) => invoke("request_feedback", { turnId }),
  setSimulateFailure: (on) => invoke("set_simulate_failure", { on }),
};
