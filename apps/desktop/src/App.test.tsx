import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import App from "./App";
import { Markdown, normalizeMath } from "./Markdown";
import type { Api } from "./api";
import type { CommandError, SessionView, Turn } from "./types";

const session = {
  id: "11111111-2222-3333-4444-555555555555",
  profileId: "p",
  courseId: "vix-and-market-risk",
  courseVersion: "0.2-draft",
  lessonId: "vix-01-what-vix-measures",
  lessonVersion: "0.1.0",
  status: "active",
  createdAt: "2026-12-16T15:00:00.000Z",
  updatedAt: "2026-12-16T15:00:00.000Z",
};

function turn(partial: Partial<Turn> & Pick<Turn, "id" | "seq" | "role" | "content" | "status">): Turn {
  return {
    sessionId: session.id,
    respondsToTurnId: null,
    instructorMode: null,
    provider: null,
    model: null,
    scopeCategory: null,
    gatingOutcome: null,
    failureReason: null,
    attemptCount: 0,
    feedbackJson: null,
    createdAt: "2026-12-16T15:00:00.000Z",
    updatedAt: "2026-12-16T15:00:00.000Z",
    ...partial,
  };
}

function instructorFor(student: Turn, seq: number, content: string): Turn {
  return turn({
    id: `i-${student.id}`,
    seq,
    role: "instructor",
    content,
    status: "delivered",
    respondsToTurnId: student.id,
    instructorMode: "demo",
  });
}

function fakeApi(initial: SessionView, overrides: Partial<Api> = {}): Api {
  let seq = initial.turns.length;
  return {
    appInfo: vi.fn(async () => ({
      appVersion: "0.1.0",
      instructorMode: "demo" as const,
      liveAvailable: false,
      liveUnavailableReason: "not configured",
      simulateFailure: false,
      databasePath: "C:\\data\\mrl.sqlite3",
    })),
    getLesson: vi.fn(async () => ({
      meta: { courseId: "vix-and-market-risk", lessonId: "vix-01-what-vix-measures", lessonNumber: 1, lessonVersion: "0.1.0" },
      title: "Lesson 1 — What the VIX Measures",
      body: "# Lesson 1 — What the VIX Measures\n\nBody text.",
      guidedPractice: "- VIX: rises from 19 to 23.",
    })),
    openSession: vi.fn(async () => initial),
    submitTurn: vi.fn(async (_sid: string, text: string) =>
      turn({ id: `s${++seq}`, seq, role: "student", content: text, status: "pending" }),
    ),
    requestFeedback: vi.fn(async (turnId: string) => {
      const student = turn({ id: turnId, seq, role: "student", content: "x", status: "evaluated" });
      return { studentTurn: student, instructorTurn: instructorFor(student, ++seq, `Feedback for ${turnId}`), escalation: "none" as const };
    }),
    setSimulateFailure: vi.fn(async (on: boolean) => on),
    ...overrides,
  };
}

const empty: SessionView = { session, turns: [], resumed: false };

describe("App", () => {
  it("labels the instructor as Demo / Mock, never as AI", async () => {
    render(<App api={fakeApi(empty)} />);
    expect(await screen.findByTestId("mode-badge")).toHaveTextContent("Demo / Mock instructor: scripted responses, not AI");
    expect(screen.getByText("Live AI: not available")).toBeInTheDocument();
  });

  it("restores a saved session with every turn in order", async () => {
    const s1 = turn({ id: "s1", seq: 1, role: "student", content: "First answer", status: "evaluated" });
    const s2 = turn({ id: "s2", seq: 3, role: "student", content: "Second answer", status: "evaluated" });
    const resumed: SessionView = {
      session,
      resumed: true,
      turns: [s1, instructorFor(s1, 2, "First feedback"), s2, instructorFor(s2, 4, "Second feedback")],
    };
    render(<App api={fakeApi(resumed)} />);
    const list = await screen.findByRole("list", { name: "Conversation turns" });
    const items = within(list).getAllByTestId("turn");
    expect(items.map((i) => i.textContent?.match(/(First|Second) (answer|feedback)/)?.[0])).toEqual([
      "First answer",
      "First feedback",
      "Second answer",
      "Second feedback",
    ]);
    expect(screen.getByTestId("session-bar")).toHaveTextContent(`Resumed saved session · ${session.id}`);
    expect(within(list).getAllByText("Demo · scripted, not AI")).toHaveLength(2);
  });

  it("saves a free-text message, then shows the instructor's feedback", async () => {
    const api = fakeApi(empty);
    render(<App api={api} />);
    const box = await screen.findByLabelText(/Write in your own words/);
    await userEvent.type(box, "I'm not sure what the VIX adds");
    await userEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(api.submitTurn).toHaveBeenCalledWith(session.id, "I'm not sure what the VIX adds");
    expect(await screen.findByText("Feedback for s1")).toBeInTheDocument();
    expect(api.requestFeedback).toHaveBeenCalledWith("s1");
    expect(box).toHaveValue("");
  });

  it("keeps a failed message visible and retries the same turn without duplicating it", async () => {
    let fail = true;
    const failed = turn({ id: "s1", seq: 1, role: "student", content: "VIX rose", status: "failed", failureReason: "simulated gateway failure" });
    const api = fakeApi(empty, {
      requestFeedback: vi.fn(async (turnId: string) => {
        if (fail) {
          const err: CommandError = { kind: "provider", message: "unavailable", turn: failed };
          throw err;
        }
        const student = { ...failed, status: "evaluated" as const, failureReason: null };
        return { studentTurn: student, instructorTurn: instructorFor(student, 2, `Feedback for ${turnId}`), escalation: "none" as const };
      }),
    });
    render(<App api={api} />);
    await userEvent.type(await screen.findByLabelText(/Write in your own words/), "VIX rose");
    await userEvent.click(screen.getByRole("button", { name: "Send" }));

    expect(await screen.findByRole("alert")).toHaveTextContent("Your message is saved");
    expect(screen.getByText("VIX rose")).toBeInTheDocument();
    expect(screen.getByText(/feedback not received/)).toBeInTheDocument();
    // New messages are blocked until the unanswered one is resolved.
    expect(screen.getByRole("button", { name: "Send" })).toBeDisabled();

    fail = false;
    await userEvent.click(screen.getByRole("button", { name: "Retry" }));
    expect(await screen.findByText("Feedback for s1")).toBeInTheDocument();
    expect(api.submitTurn).toHaveBeenCalledTimes(1);
    expect(api.requestFeedback).toHaveBeenNthCalledWith(2, "s1");
    expect(screen.getAllByText("VIX rose")).toHaveLength(1);
  });

  it("offers Retry for a message interrupted by closing the app", async () => {
    const interrupted = turn({
      id: "s1",
      seq: 1,
      role: "student",
      content: "Saved before close",
      status: "failed",
      failureReason: "interrupted: the app closed before feedback arrived",
    });
    render(<App api={fakeApi({ session, resumed: true, turns: [interrupted] })} />);
    expect(await screen.findByText("Saved before close")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Retry" })).toBeInTheDocument();
  });

  it("keeps the draft when the message could not be saved", async () => {
    const api = fakeApi(empty, {
      submitTurn: vi.fn(async () => {
        const err: CommandError = { kind: "store", message: "database error: disk I/O error", turn: null };
        throw err;
      }),
    });
    render(<App api={api} />);
    const box = await screen.findByLabelText(/Write in your own words/);
    await userEvent.type(box, "My answer");
    await userEvent.click(screen.getByRole("button", { name: "Send" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Your message was not saved");
    expect(box).toHaveValue("My answer");
    expect(api.requestFeedback).not.toHaveBeenCalled();
  });
});

describe("normalizeMath", () => {
  it("converts \\[ \\] display math to $$ blocks for rendering", () => {
    expect(normalizeMath("a \\[ x^2 \\] b")).toBe("a $$\nx^2\n$$ b");
  });

  it("renders lesson display math with KaTeX", () => {
    const { container } = render(<Markdown source={"\\[\n0.20 \\times \\sqrt{30/365} \\approx 0.0574\n\\]"} />);
    expect(container.querySelector(".katex-display")).not.toBeNull();
  });
});
