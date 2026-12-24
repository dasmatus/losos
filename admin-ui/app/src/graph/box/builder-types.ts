/* Made by scripts/graph.ts from backend/graphql/builder.graphql: change that. */

import type { WidgetFile } from "./look-types";

export interface Builder {
  available: boolean;
  reason: string | null;
  model: string | null;
  /** Null while the model is not there to ask. */
  builds: BuildSummary[] | null;
}

export interface BuildSummary {
  id: string;
  kind: string;
  status: string;
  prompt: string;
  revision: boolean;
  created_at: number;
  finished_at: number | null;
  /** Lines of the answer written so far. */
  lines: number;
  /** The box found a mistake and the model is writing the code again. */
  fixing: boolean;
  /** How many steps the build has taken. */
  steps: number;
  fault: string | null;
  has_source: boolean;
}

export interface Build {
  steps: BuildStep[];
  /** An app the build asks the page to try in its preview now. */
  trial: BuildTrial | null;
  /** The answer ran into its length limit; the widget may be unfinished. */
  at_limit: boolean;
  files: WidgetFile[] | null;
  /** The name the model gave an app. */
  name: string | null;
  /** An app compiled for the app frame, when it compiles. */
  code: string | null;
  /** What the box's checks still find wrong, as sentences. */
  problems: string[];
  /** What the model says it made, in the page's language. */
  notes: string | null;
  prompt: string;
  id: string;
  kind: string;
  status: string;
  revision: boolean;
  created_at: number;
  finished_at: number | null;
  /** Lines of the answer written so far. */
  lines: number;
  /** The box found a mistake and the model is writing the code again. */
  fixing: boolean;
  fault: string | null;
}

export interface BuildStep {
  kind: string;
  running: boolean;
  /** What it found wrong, as sentences. */
  problems: string[];
  /** For a try: what the app showed, a line per element. */
  shown: string[];
  /** For a try: no page was open to try the app in. */
  skipped: boolean;
  started_at: number;
}

export interface BuildTrial {
  id: string;
  code: string;
}

export interface BuilderBuildStartInput {
  prompt: string;
  /** widget or app; widget when left out. */
  kind?: string | null;
  /** What to change: a widget's files, each `{name, content}`, or an app's source as text. */
  base?: unknown;
  /** en, sk or de; en when left out. */
  lang?: string | null;
}

export interface PostBuilderTried {
  taken: boolean;
}

export interface BuildTriedInput {
  trial: string;
  shown?: string[] | null;
  pressed?: string | null;
  kept?: string[] | null;
  chose?: string[] | null;
  keptAfterChoosing?: string[] | null;
  errors?: string[] | null;
  threwOnPress?: string[] | null;
}
