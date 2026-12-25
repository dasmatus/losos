/* Made by scripts/graph.ts from backend/src/forge/graph/schema/tracker-issues.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { IssueAi, IssueAiInput, IssueInput, IssuesChanged, IssuesInput, TrackerIssueDetail, TrackerIssues } from "./tracker-issues-types";

/** The issues that fit. Every filter but `parent`, `due`, `q`, `sort` and `limit` is a list with commas between. */
export function trackerIssues<T = TrackerIssues>(given: { project?: string | null; category?: string | null; state?: string | null; assignee?: string | null; creator?: string | null; priority?: string | null; label?: string | null; cycle?: string | null; parent?: string | null; due?: string | null; q?: string | null; sort?: string | null; key?: string | null; limit?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return repos.ask("trackerIssues", "query trackerIssues($project: String, $category: String, $state: String, $assignee: String, $creator: String, $priority: String, $label: String, $cycle: String, $parent: String, $due: String, $q: String, $sort: String, $key: String, $limit: Int) { trackerIssues(project: $project, category: $category, state: $state, assignee: $assignee, creator: $creator, priority: $priority, label: $label, cycle: $cycle, parent: $parent, due: $due, q: $q, sort: $sort, key: $key, limit: $limit) { issues { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments children childrenClosed created updated startedAt completedAt canceledAt url } } }", given, options);
}

/** One issue and all that is around it. */
export function trackerIssue<T = TrackerIssueDetail>(given: { key: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("trackerIssue", "query trackerIssue($key: String!) { trackerIssue(key: $key) { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments { id author body created updated } children { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments children childrenClosed created updated startedAt completedAt canceledAt url } childrenClosed created updated startedAt completedAt canceledAt url project { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } parent { key title state { id projectId name category color position } priority assignee url } activity { id actor kind detail created } relations { id kind issue { key title state { id projectId name category color position } priority assignee url } } links { id kind owner repo target title actor closes created url } subscribers subscribed permission } }", given, options);
}

/** Writes an issue. */
export function issueCreate<T = TrackerIssueDetail>(given: { input: IssueInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueCreate", "mutation issueCreate($input: IssueInput!) { issueCreate(input: $input) { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments { id author body created updated } children { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments children childrenClosed created updated startedAt completedAt canceledAt url } childrenClosed created updated startedAt completedAt canceledAt url project { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } parent { key title state { id projectId name category color position } priority assignee url } activity { id actor kind detail created } relations { id kind issue { key title state { id projectId name category color position } priority assignee url } } links { id kind owner repo target title actor closes created url } subscribers subscribed permission } }", given, options);
}

/** Changes an issue: what is left out stays, null empties. */
export function issueEdit<T = TrackerIssueDetail>(given: { key: string; input: IssueInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueEdit", "mutation issueEdit($key: String!, $input: IssueInput!) { issueEdit(key: $key, input: $input) { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments { id author body created updated } children { id projectId key number title body state { id projectId name category color position } priority estimate assignee creator cycleId parentId parentKey due sort repo { owner name number } labels { id name color description } comments children childrenClosed created updated startedAt completedAt canceledAt url } childrenClosed created updated startedAt completedAt canceledAt url project { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } parent { key title state { id projectId name category color position } priority assignee url } activity { id actor kind detail created } relations { id kind issue { key title state { id projectId name category color position } priority assignee url } } links { id kind owner repo target title actor closes created url } subscribers subscribed permission } }", given, options);
}

/** Makes one change to many issues. */
export function issuesEdit<T = IssuesChanged>(given: { input: IssuesInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issuesEdit", "mutation issuesEdit($input: IssuesInput!) { issuesEdit(input: $input) { changed } }", given, options);
}

/** Deletes an issue. */
export function issueDelete<T = boolean>(given: { key: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueDelete", "mutation issueDelete($key: String!) { issueDelete(key: $key) }", given, options);
}

/** Asks the box's code model about an issue: `breakdown` or `summary`. */
export function issueAi<T = IssueAi>(given: { key: string; input: IssueAiInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("issueAi", "mutation issueAi($key: String!, $input: IssueAiInput!) { issueAi(key: $key, input: $input) { text items } }", given, options);
}
