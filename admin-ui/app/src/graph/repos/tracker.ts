/* Made by scripts/graph.ts from backend/src/forge/graph/schema/tracker.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { InboxReadInput, TrackerHome, TrackerInbox, TrackerView, Unread, ViewInput } from "./tracker-types";

/** The projects, the views and the people, for the tracker's front page. */
export function trackerHome<T = TrackerHome>(options: AskOptions = {}): Promise<T> {
  return repos.ask("trackerHome", "query trackerHome { trackerHome { me projects { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } views { id owner name query { project category state assignee creator priority label cycle parent due q sort key limit } layout groupBy shared created } unread assigned people { login fullName } ai today } }", {}, options);
}

/** The caller's views and the shared ones. */
export function trackerViews<T = TrackerView[]>(options: AskOptions = {}): Promise<T> {
  return repos.ask("trackerViews", "query trackerViews { trackerViews { id owner name query { project category state assignee creator priority label cycle parent due q sort key limit } layout groupBy shared created } }", {}, options);
}

/** What happened to the issues the caller follows. */
export function trackerInbox<T = TrackerInbox>(options: AskOptions = {}): Promise<T> {
  return repos.ask("trackerInbox", "query trackerInbox { trackerInbox { items { id ticketId kind actor detail created read issue { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments children childrenClosed created updated startedAt completedAt canceledAt url } } unread } }", {}, options);
}

/** Saves a view. */
export function viewCreate<T = TrackerView>(given: { input: ViewInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("viewCreate", "mutation viewCreate($input: ViewInput!) { viewCreate(input: $input) { id owner name query { project category state assignee creator priority label cycle parent due q sort key limit } layout groupBy shared created } }", given, options);
}

/** Changes a view; what is left out stays. */
export function viewEdit<T = TrackerView>(given: { id: number; input: ViewInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("viewEdit", "mutation viewEdit($id: Int!, $input: ViewInput!) { viewEdit(id: $id, input: $input) { id owner name query { project category state assignee creator priority label cycle parent due q sort key limit } layout groupBy shared created } }", given, options);
}

/** Deletes a view. */
export function viewDelete<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("viewDelete", "mutation viewDelete($id: Int!) { viewDelete(id: $id) }", given, options);
}

/** Marks what is in the inbox as read, or as not read. */
export function inboxRead<T = Unread>(given: { input: InboxReadInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("inboxRead", "mutation inboxRead($input: InboxReadInput!) { inboxRead(input: $input) { unread } }", given, options);
}
