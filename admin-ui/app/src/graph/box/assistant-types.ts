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
}

export interface AssistantStatus {
  /** The box runs a language model at all. */
  available: boolean;
  /** Its model is pulled and answering. */
  ready: boolean | null;
  model: string | null;
  /** Ask AI in LosOS Office may run. Unset on an older box means yes. */
  office: boolean | null;
  /** Ask AI in the other apps may run. Unset on an older box means yes. */
  assistant: boolean | null;
}

export interface AssistantAsk {
  id: string;
  state: string;
  answer: string;
  /** Some of the material did not fit and was cut. */
  cut: boolean;
  /** The model is still reasoning before it answers. */
  thinking: boolean | null;
  /** The answer started to repeat itself and was cut there. */
  repeated: boolean | null;
  error: string | null;
}

export interface AssistantAskInput {
  question: string;
  sources: AssistantSourceInput[];
  lang: string;
  context: string;
}

export interface AssistantSourceInput {
  title: string;
  text: string;
}
