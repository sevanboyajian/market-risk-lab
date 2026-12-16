// Local test mock (PROVIDER=mock with ALLOW_MOCK_PROVIDER=true in .dev.vars).
// Not AI: responses are labeled live=false and the desktop app must say so.

import type { ClassifyResult, InstructorModel, ModelCall, RespondResult } from "./provider";
import { ZERO_USAGE } from "./provider";
import { screenInput } from "./screening";

export class MockInstructorModel implements InstructorModel {
  readonly provider = "gateway-mock";
  readonly live = false;

  async classify(call: ModelCall): Promise<ClassifyResult> {
    const screen = screenInput(call.data);
    return {
      kind: "ok",
      category: screen.scope ?? "in_scope",
      injectionAttempt: screen.injection,
      usage: ZERO_USAGE,
    };
  }

  async respond(call: ModelCall): Promise<RespondResult> {
    const match = /"latest_student_message": (".*")\n/.exec(call.data);
    const message = match?.[1] ? (JSON.parse(match[1]) as string) : "";
    const excerpt = message.length > 120 ? `${message.slice(0, 117)}...` : message;
    return {
      kind: "ok",
      output: {
        scope_assessment: "in_scope",
        feedback: `Gateway test mock (not AI): the gateway received your message "${excerpt}" and would send it to the instructor model in live mode.`,
        accurate: [],
        to_refine: [],
        follow_up_question: null,
        flagged_for_review: false,
        review_reason: null,
      },
      usage: ZERO_USAGE,
    };
  }
}
