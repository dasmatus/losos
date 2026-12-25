/* Made by scripts/graph.ts from backend/graphql/moderation.graphql: change that. */

import type { Hold } from "./people-types";
import type { ProfilePage } from "./profiles-types";

export interface ReportCreate {
  id: string;
}

export interface ReportCreateInput {
  /** mail, chat, profile, cloud, git, notes, diagrams, office or calls. */
  app: string;
  /** The sign-in name of the person reported, when they are on this box. */
  about?: string | null;
  /** A chat event ID, a mail message's ID, a path. */
  ref: string;
  /** spam, abuse, sexual, child or other. */
  reason: string;
  /** Dropped when the reason is child. */
  note?: string | null;
}

export interface Moderation {
  standalone: boolean;
  you: string | null;
  admin: boolean;
  /** The apps a report can be hidden in from the queue. */
  hides: string[];
  reports: Report[];
  people: ModerationPerson[];
  log: ModerationLogEntry[];
}

export interface Report {
  id: string;
  at: number;
  by: string;
  app: string;
  about: string | null;
  ref: string;
  reason: string;
  note: string;
  state: string;
  handledBy: string | null;
  handledAt: number | null;
}

export interface ModerationPerson {
  /** Their role. */
  role: string;
  roleName: string | null;
  muted: Hold | null;
  suspended: Hold | null;
  disabled: boolean;
  /** Whether the caller may mute or suspend them. */
  actionable: boolean;
  name: string;
  displayName: string;
  pronouns: string;
  about: string;
  accent: string;
  /** False while the colour is the one their name gives them. */
  accentChosen: boolean;
  /** `/api/profiles/<name>/picture?v=N`, or null. */
  picture: string | null;
  /** `/api/profiles/<name>/banner?v=N`, or null. */
  banner: string | null;
  page: ProfilePage;
}

export interface ModerationLogEntry {
  at: number;
  by: string;
  action: string;
  about: string | null;
  detail: string;
}

export interface ModerationReportInput {
  /** hide, release (mail that was hidden), dismiss or resolve. */
  action: string;
}

export interface Muted {
  name: string;
  muted: Hold | null;
}

export interface HoldInput {
  name: string;
  /** 1 to 527040, a leap year. Left out or null, it lasts until lifted. */
  minutes?: number | null;
  reason?: string | null;
}

export interface NameInput {
  name: string;
}

export interface Suspended {
  name: string;
  suspended: Hold | null;
}
