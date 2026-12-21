/* The box's AI on what the person shows it (backend/plugins/assistant):
 * the status, and one ask at a time that the page polls. */

import { call, type RequestOptions } from "./api";

export interface AssistantStatus {
  /** The box runs a language model at all. */
  available: boolean;
  /** Its model is pulled and answering. */
  ready?: boolean;
  model?: string;
  /** Ask AI in LosOS Office may run. Unset on an older box means yes. */
  office?: boolean;
  /** Ask AI in the other apps may run. Unset on an older box means yes. */
  assistant?: boolean;
}

/** GET /api/ai: the master switch and each feature as they are now. */
export interface AiView {
  disable: boolean;
  office: boolean;
  assistant: boolean;
  builder: boolean;
  tag: boolean;
  review: boolean;
  issues: boolean;
  lend: boolean;
  skypilot: boolean;
  callsAgent: boolean;
  faces: boolean;
}

/** GET /api/ai. */
export function getAi(options: RequestOptions = {}): Promise<AiView> {
  return call<AiView>("/api/ai", options);
}

/** Something the person chose to show the model: a file, a note, a thread. */
export interface AssistantSource {
  title: string;
  text: string;
}

export interface AssistantAsk {
  id: string;
  state: "queued" | "running" | "done" | "failed" | "stopped";
  answer: string;
  /** Some of the material did not fit and was cut. */
  cut: boolean;
  /** The model is still reasoning before it answers. */
  thinking?: boolean;
  /** The answer started to repeat itself and was cut there. */
  repeated?: boolean;
  error?: string;
}

/** GET /api/assistant. */
export function getAssistant(options: RequestOptions = {}): Promise<AssistantStatus> {
  return call<AssistantStatus>("/api/assistant", options);
}

/** POST /api/assistant/asks. A 429 means the model is busy with another. */
export function askAssistant(
  ask: { question: string; sources: AssistantSource[]; lang: string; context: string },
  options: RequestOptions = {},
): Promise<AssistantAsk> {
  return call<AssistantAsk>("/api/assistant/asks", {
    ...options,
    method: "POST",
    contentType: "application/json",
    body: JSON.stringify(ask),
  });
}

/** GET /api/assistant/asks/{id}. */
export function getAssistantAsk(id: string, options: RequestOptions = {}): Promise<AssistantAsk> {
  return call<AssistantAsk>(`/api/assistant/asks/${encodeURIComponent(id)}`, options);
}

/** DELETE /api/assistant/asks/{id}: stop it. */
export function stopAssistantAsk(id: string): Promise<AssistantAsk> {
  return call<AssistantAsk>(`/api/assistant/asks/${encodeURIComponent(id)}`, { method: "DELETE" });
}
