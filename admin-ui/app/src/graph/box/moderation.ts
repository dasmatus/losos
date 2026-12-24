/* Made by scripts/graph.ts from backend/graphql/moderation.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { HoldInput, Moderation, ModerationReportInput, Muted, NameInput, Report, ReportCreate, ReportCreateInput, Suspended } from "./moderation-types";

/** Open reports, who is muted or suspended, and the moderation log. */
export function moderationLog<T = Moderation>(options: AskOptions = {}): Promise<T> {
  return box.ask("moderationLog", "query moderationLog { moderationLog { standalone you admin hides reports { id at by app about ref reason note state handledBy handledAt } people { role roleName muted { at by until reason } suspended { at by until reason } disabled actionable name displayName pronouns about accent accentChosen picture banner page { accolades { emblem title note } words { title body } showcases } } log { at by action about detail } } }", {}, options);
}

/** Report a mail, chat message or profile to the box's moderators. */
export function reportCreate<T = ReportCreate>(given: { input: ReportCreateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("reportCreate", "mutation reportCreate($input: ReportCreateInput!) { reportCreate(input: $input) { id } }", given, options);
}

/** Act on a report: hide, release, dismiss or resolve it. */
export function moderationReport<T = Report>(given: { id: string; input: ModerationReportInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("moderationReport", "mutation moderationReport($id: String!, $input: ModerationReportInput!) { moderationReport(id: $id, input: $input) { id at by app about ref reason note state handledBy handledAt } }", given, options);
}

/** Mute someone: they keep reading but cannot send mail or change their profile. */
export function moderationMute<T = Muted>(given: { input: HoldInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("moderationMute", "mutation moderationMute($input: HoldInput!) { moderationMute(input: $input) { name muted { at by until reason } } }", given, options);
}

/** Lift someone's mute. */
export function moderationUnmute<T = Muted>(given: { input: NameInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("moderationUnmute", "mutation moderationUnmute($input: NameInput!) { moderationUnmute(input: $input) { name muted { at by until reason } } }", given, options);
}

/** Suspend someone: LosOS Login stops letting them in. Nothing of theirs is deleted. */
export function moderationSuspend<T = Suspended>(given: { input: HoldInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("moderationSuspend", "mutation moderationSuspend($input: HoldInput!) { moderationSuspend(input: $input) { name suspended { at by until reason } } }", given, options);
}

/** Lift someone's suspension. */
export function moderationUnsuspend<T = Suspended>(given: { input: NameInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("moderationUnsuspend", "mutation moderationUnsuspend($input: NameInput!) { moderationUnsuspend(input: $input) { name suspended { at by until reason } } }", given, options);
}
