// Typed wrappers around the Tauri command boundary. The UI never touches the
// database or filesystem directly.
import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, FeedbackResult, InstructorMode, LessonPayload, SessionView, Turn } from "./types";

export interface Api {
  appInfo(): Promise<AppInfo>;
  getLesson(): Promise<LessonPayload>;
  openSession(): Promise<SessionView>;
  submitTurn(sessionId: string, text: string): Promise<Turn>;
  requestFeedback(turnId: string): Promise<FeedbackResult>;
  setSimulateFailure(on: boolean): Promise<boolean>;
  /** Verifies the gateway and saves the token in the OS credential store. */
  connectLive(gatewayUrl: string, token: string): Promise<AppInfo>;
  setInstructorMode(mode: InstructorMode): Promise<AppInfo>;
  disconnectLive(): Promise<AppInfo>;
}

export const tauriApi: Api = {
  appInfo: () => invoke("app_info"),
  getLesson: () => invoke("get_lesson"),
  openSession: () => invoke("open_session"),
  submitTurn: (sessionId, text) => invoke("submit_turn", { sessionId, text }),
  requestFeedback: (turnId) => invoke("request_feedback", { turnId }),
  setSimulateFailure: (on) => invoke("set_simulate_failure", { on }),
  connectLive: (gatewayUrl, token) => invoke("connect_live", { gatewayUrl, token }),
  setInstructorMode: (mode) => invoke("set_instructor_mode", { mode }),
  disconnectLive: () => invoke("disconnect_live"),
};
