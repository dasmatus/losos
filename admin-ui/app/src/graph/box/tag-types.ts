/* Made by scripts/graph.ts from backend/graphql/tag.graphql: change that. */

export interface Tag {
  /** The three fixed visibilities in Git's order, private first. */
  levels: string[];
  areas: TagArea[];
  assistants: TagAssistant[];
  skills: TagSkill[];
  /** The person's own companion clearance, or the admin's own. */
  clearance: string;
  jobs: TagJob[];
  conversations: TagConversation[];
}

export interface TagArea {
  kind: string;
  owner: string;
  ref: string;
  /** One of the three shared visibilities, not a free-text level. */
  level: string;
}

export interface TagAssistant {
  slug: string;
  display: string;
  prompt: string;
  /** What this bot may read, from the same three as a Git repository. */
  clearance: string;
  owner: string;
  enabled: boolean;
  /** Per-assistant Ollama model on the box; empty = box default (`losos.tag.model`). */
  model: string;
  /** Accent colour and mascot; empty = the defaults above. */
  color: string;
  icon: string;
  /** The MCP servers it may call, by slug. */
  mcps: string[];
}

export interface TagSkill {
  slug: string;
  display: string;
  prompt: string;
  owner: string;
  builtin: boolean;
}

export interface TagJob {
  id: string;
  origin: string;
  person: string;
  assistant: string;
  room: string | null;
  question: string;
  state: string;
  answer: string;
  error: string | null;
  handoffs: number;
}

export interface TagConversation {
  id: string;
  person: string;
  assistant: string;
  room: string | null;
  question: string;
  answer: string;
  handoffs: number;
}

export interface TagArea2 {
  ok: boolean;
}

export interface TagAreaInput {
  kind: string;
  owner?: string | null;
  ref: string;
  /** One of the three shared visibilities, not a free-text level. */
  level: string;
}

export interface TagAssistant2 {
  ok: boolean;
}

export interface TagAssistantInput {
  slug: string;
  display: string;
  prompt?: string | null;
  /** What this bot may read, from the same three as a Git repository. */
  clearance: string;
  owner?: string | null;
  enabled?: boolean | null;
  /** Per-assistant Ollama model on the box; empty = box default (`losos.tag.model`). */
  model?: string | null;
  /** Accent colour and mascot; empty = the defaults above. */
  color?: string | null;
  icon?: string | null;
  /** The MCP servers it may call, by slug; none when left out. */
  mcps?: string[] | null;
}

export interface TagSkill2 {
  ok: boolean;
}

export interface TagSkillInput {
  slug: string;
  display: string;
  prompt: string;
  owner?: string | null;
  /** Keep it true when changing a skill LosOS came with. */
  builtin?: boolean | null;
}

export interface TagSkillRemove {
  ok: boolean;
}

export interface PutTagClearance {
  ok: boolean;
}

export interface PutTagClearanceInput {
  /** private, internal or public. */
  level: string;
}

export interface TagAsk {
  id: string;
  state: string;
}

export interface TagAskInput {
  grounded?: boolean | null;
  voice?: boolean | null;
  skills?: string[] | null;
  room?: string | null;
  assistant?: string | null;
  question: string;
}

export interface TagAnswer {
  id: string;
  state: string;
  /** The answer so far; it grows while the turn runs. */
  answer: string;
  error: string | null;
}

export interface TagAskStop {
  ok: boolean;
}

export interface Suggestion {
  suggest: boolean;
  assistant: string;
}
