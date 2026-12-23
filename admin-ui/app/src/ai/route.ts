/* Whether the box's AI answers a feature, or nothing does.
 *
 * Every AI answer comes from the box's own model (modules/builder.nix);
 * nothing runs in the browser. A feature answers when the master switch
 * (losos.ai.disable) is off, its own switch is on and the box is ready. */

export type AiFeature =
  | "ask-ai"
  | "office-ask-ai"
  | "issue-breakdown"
  | "issue-summary"
  | "build-with-ai"
  | "assistants"
  | "code-review"
  | "call-agent";

/* Where a feature runs: on the box, or not at all. */
export type RouteResult = "box" | "off";

export interface RouteOptions {
  /* The AI master switch: losos.ai.disable is off. */
  aiOn: boolean;
  /* This feature's own switch. */
  featureOn: boolean;
  /* The box's own model is pulled and answering. */
  boxReady: boolean;
}

/* Which side runs a feature. */
export function route({ aiOn, featureOn, boxReady }: RouteOptions): RouteResult {
  return aiOn && featureOn && boxReady ? "box" : "off";
}
