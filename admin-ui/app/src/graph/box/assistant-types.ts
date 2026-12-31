/* Made by scripts/graph.ts from backend/graphql/assistant.graphql: change that. */

export interface Ai {
  disable: boolean;
  office: boolean;
  assistant: boolean;
  builder: boolean;
  tag: boolean;
  review: boolean;
  issues: boolean;
  lend: boolean;
  callsAgent: boolean;
  faces: boolean;
  /** Repairing services that do not start, with OpenCode. */
  repair: boolean;
}

export interface AssistantStatus {
  /** The box runs a language model at all. */
  available: boolean;
  /** Its model is pulled and answering. */
  ready: boolean | null;
  model: string | null;
  /** Ask AI in LosOS Office may run. */
  office: boolean;
  /** Ask AI in the other apps may run. */
  assistant: boolean;
}

export interface AssistantAsk {
  id: string;
  /** queued, running, done, failed or stopped. */
  state: string;
  answer: string;
  /** Some of the material did not fit and was cut. */
  cut: boolean;
  /** The model is still reasoning before it answers. */
  thinking: boolean;
  /** The answer started to repeat itself and was cut there. */
  repeated: boolean;
  /** What it read of the box's handbook, the best place first. */
  pages: HandbookPlace[];
  error: string | null;
}

export interface HandbookPlace {
  /** The page, and the heading after a ›. */
  title: string;
  /** Its address on the box, below /handbook/. */
  href: string;
}

export interface AssistantAskInput {
  question: string;
  sources?: AssistantSourceInput[] | null;
  /** en, sk or de; en when left out. */
  lang?: string | null;
  /** office for LosOS Office; anything else is another app. */
  context?: string | null;
}

export interface AssistantSourceInput {
  title?: string | null;
  text: string;
}
