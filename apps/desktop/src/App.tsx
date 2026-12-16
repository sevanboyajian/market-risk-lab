import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { tauriApi, type Api } from "./api";
import { Markdown } from "./Markdown";
import {
  isCommandError,
  type AppInfo,
  type LessonPayload,
  type SessionView,
  type Turn,
} from "./types";

function errorMessage(err: unknown): string {
  if (isCommandError(err)) return err.message;
  if (err instanceof Error) return err.message;
  return String(err);
}

function formatTime(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime()) ? iso : date.toLocaleString();
}

/** Inserts or replaces turns by id, keeping the list ordered by sequence. */
function upsertTurns(turns: Turn[], updates: Turn[]): Turn[] {
  const byId = new Map(turns.map((t) => [t.id, t]));
  for (const u of updates) byId.set(u.id, u);
  return [...byId.values()].sort((a, b) => a.seq - b.seq);
}

function awaitingFeedback(turn: Turn): boolean {
  return turn.role === "student" && (turn.status === "pending" || turn.status === "failed");
}

export default function App({ api = tauriApi }: { api?: Api }) {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [lesson, setLesson] = useState<LessonPayload | null>(null);
  const [view, setView] = useState<SessionView | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [requestingId, setRequestingId] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let cancelled = false;
    Promise.all([api.appInfo(), api.getLesson(), api.openSession()])
      .then(([i, l, v]) => {
        if (cancelled) return;
        setInfo(i);
        setLesson(l);
        setView(v);
      })
      .catch((err: unknown) => {
        if (!cancelled) setLoadError(errorMessage(err));
      });
    return () => {
      cancelled = true;
    };
  }, [api]);

  const turnCount = view?.turns.length ?? 0;
  useEffect(() => {
    endRef.current?.scrollIntoView?.({ behavior: "smooth", block: "end" });
  }, [turnCount, requestingId]);

  const updateTurns = useCallback((updates: Turn[]) => {
    setView((v) => (v ? { ...v, turns: upsertTurns(v.turns, updates) } : v));
  }, []);

  const runFeedback = useCallback(
    async (turn: Turn) => {
      setNotice(null);
      setRequestingId(turn.id);
      updateTurns([{ ...turn, status: "pending", failureReason: null }]);
      try {
        const result = await api.requestFeedback(turn.id);
        updateTurns([result.studentTurn, result.instructorTurn]);
      } catch (err) {
        if (isCommandError(err) && err.kind === "provider" && err.turn) {
          updateTurns([err.turn]);
          setNotice("The instructor is unavailable right now. Your message is saved; use Retry when ready.");
        } else {
          updateTurns([{ ...turn, status: "failed", failureReason: errorMessage(err) }]);
          setNotice(errorMessage(err));
        }
      } finally {
        setRequestingId(null);
      }
    },
    [api, updateTurns],
  );

  const send = useCallback(async () => {
    if (!view || !draft.trim() || submitting) return;
    setSubmitting(true);
    setNotice(null);
    let saved: Turn;
    try {
      saved = await api.submitTurn(view.session.id, draft);
    } catch (err) {
      // Not saved: keep the draft in the box so nothing is lost.
      setNotice(`Your message was not saved: ${errorMessage(err)}`);
      setSubmitting(false);
      return;
    }
    updateTurns([saved]);
    setDraft("");
    setSubmitting(false);
    await runFeedback(saved);
  }, [api, draft, runFeedback, submitting, updateTurns, view]);

  const toggleFailure = useCallback(
    async (on: boolean) => {
      const actual = await api.setSimulateFailure(on);
      setInfo((i) => (i ? { ...i, simulateFailure: actual } : i));
    },
    [api],
  );

  if (loadError) {
    return (
      <main className="fatal" role="alert">
        <h1>Market Risk Lab could not start</h1>
        <p>{loadError}</p>
      </main>
    );
  }
  if (!info || !lesson || !view) {
    return <main className="loading">Loading your lesson…</main>;
  }

  const isDemo = info.instructorMode === "demo";
  const unresolved = view.turns.find(awaitingFeedback);
  const composerDisabled = submitting || unresolved !== undefined;

  return (
    <div className="app">
      <header className="app-header">
        <div>
          <h1>Market Risk Lab</h1>
          <p className="subtitle">VIX &amp; Market Risk · educational use only · all market data is hypothetical</p>
        </div>
        <div className="mode">
          {isDemo ? (
            <span className="badge badge-demo" data-testid="mode-badge">
              Demo / Mock instructor: scripted responses, not AI
            </span>
          ) : (
            <span className="badge badge-live" data-testid="mode-badge">
              Live AI instructor
            </span>
          )}
          {!info.liveAvailable && (
            <span className="live-unavailable" title={info.liveUnavailableReason}>
              Live AI: not available
            </span>
          )}
        </div>
      </header>

      <div className="panes">
        <section className="lesson-pane" aria-label="Lesson">
          <div className="pane-meta">
            Lesson {lesson.meta.lessonNumber} · version {lesson.meta.lessonVersion}
          </div>
          <article className="lesson-body">
            <Markdown source={lesson.body} />
          </article>
        </section>

        <section className="conversation-pane" aria-label="Instructor conversation">
          <div className="session-bar" data-testid="session-bar">
            {view.resumed ? "Resumed saved session" : "New session"} ·{" "}
            <span className="mono" title="Session ID">
              {view.session.id}
            </span>{" "}
            · lesson v{view.session.lessonVersion}
          </div>

          <div className="turns">
            {lesson.guidedPractice && (
              <div className="turn turn-prompt">
                <div className="turn-head">
                  <strong>Guided practice</strong>
                  <span className="badge badge-hypo">Hypothetical scenario</span>
                </div>
                <Markdown source={lesson.guidedPractice} />
              </div>
            )}

            <ol className="turn-list" aria-label="Conversation turns">
              {view.turns.map((turn) => (
                <TurnItem
                  key={turn.id}
                  turn={turn}
                  requesting={requestingId === turn.id}
                  onRetry={requestingId ? undefined : () => void runFeedback(turn)}
                />
              ))}
            </ol>
            <div ref={endRef} />
          </div>

          {notice && (
            <div className="notice" role="alert">
              {notice}
            </div>
          )}

          <form
            className="composer"
            onSubmit={(e) => {
              e.preventDefault();
              void send();
            }}
          >
            <label htmlFor="draft" className="composer-label">
              Write in your own words. You can answer, ask a question, say you're unsure, or challenge the instructor.
            </label>
            <textarea
              id="draft"
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
                  e.preventDefault();
                  void send();
                }
              }}
              rows={4}
              placeholder={
                unresolved ? "Waiting for feedback on your last message…" : "Type your response (Ctrl+Enter to send)"
              }
            />
            <div className="composer-actions">
              {unresolved && <span className="hint">Feedback on your last message is needed before you continue.</span>}
              <button type="submit" disabled={composerDisabled || !draft.trim()}>
                Send
              </button>
            </div>
          </form>

          {isDemo && (
            <details className="demo-controls">
              <summary>Demo controls</summary>
              <label>
                <input
                  type="checkbox"
                  checked={info.simulateFailure}
                  onChange={(e) => void toggleFailure(e.target.checked)}
                />{" "}
                Simulate instructor unavailable (tests failure and retry)
              </label>
              <p className="mono small">Local data: {info.databasePath}</p>
              <p className="small">App version {info.appVersion}</p>
            </details>
          )}
        </section>
      </div>
    </div>
  );
}

function TurnItem({
  turn,
  requesting,
  onRetry,
}: {
  turn: Turn;
  requesting: boolean;
  onRetry?: () => void;
}) {
  if (turn.role === "instructor") {
    return (
      <li className="turn turn-instructor" data-testid="turn" data-role="instructor">
        <div className="turn-head">
          <strong>Instructor</strong>
          {turn.instructorMode === "demo" ? (
            <span className="badge badge-demo">Demo · scripted, not AI</span>
          ) : (
            <span className="badge badge-live">Live AI</span>
          )}
          <time>{formatTime(turn.createdAt)}</time>
        </div>
        <Markdown source={turn.content} />
      </li>
    );
  }

  let status: ReactNode;
  if (turn.status === "pending" || requesting) {
    status = <span className="status status-pending">Saved · waiting for instructor feedback…</span>;
  } else if (turn.status === "failed") {
    status = (
      <span className="status status-failed">
        Saved · feedback not received{turn.failureReason ? ` (${turn.failureReason})` : ""}
        {onRetry && (
          <button type="button" className="retry" onClick={onRetry}>
            Retry
          </button>
        )}
      </span>
    );
  } else {
    status = <span className="status status-ok">Saved · feedback received</span>;
  }

  return (
    <li className="turn turn-student" data-testid="turn" data-role="student">
      <div className="turn-head">
        <strong>You</strong>
        <time>{formatTime(turn.createdAt)}</time>
      </div>
      <p className="student-text">{turn.content}</p>
      {status}
    </li>
  );
}
