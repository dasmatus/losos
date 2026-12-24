/* Made by scripts/graph.ts from backend/graphql/problems.graphql: change that. */

export interface Problems {
  /** null when this box cannot send reports (no GitHub App configured). */
  reporting: ProblemsReporting | null;
  problems: Problem[];
}

export interface ProblemsReporting {
  repository: string;
}

export interface Problem {
  /** The fingerprint, eight hex digits, the same on every box. */
  id: string;
  kind: string;
  unit: string | null;
  process: string | null;
  /** The signal's name without SIG, for a crash. */
  signal: string | null;
  /** systemd's result, for a failed unit: exit-code, timeout, … */
  result: string | null;
  /** The issue's title, in English, as GitHub would show it. */
  title: string;
  /** Unix seconds. */
  first: number;
  last: number;
  count: number;
  dismissed: boolean;
  /** The handbook page that already explains it, if one does. */
  documented: ProblemDocumented | null;
  /** Where its report went. */
  sent: ProblemSent | null;
}

export interface ProblemDocumented {
  id: string;
  page: string;
  title: ProblemDocumentedTitle;
}

export interface ProblemDocumentedTitle {
  en: string;
  sk: string;
  de: string;
}

export interface ProblemSent {
  url: string;
  existing: boolean;
  at: number;
}

export interface ProblemReport {
  problem: Problem;
  repository: string | null;
  title: string;
  /** The whole issue body, Markdown, exactly as it would be sent. */
  body: string;
}

export interface ProblemSending {
  state: string;
  uri: string | null;
  code: string | null;
  expires: number | null;
  url: string | null;
  existing: boolean | null;
  message: string | null;
}

export interface ProblemSendInput {
  note: string;
}
