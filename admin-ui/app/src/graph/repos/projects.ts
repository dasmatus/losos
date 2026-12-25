/* Made by scripts/graph.ts from backend/src/forge/graph/schema/projects.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { MemberInput, Project, ProjectInput } from "./projects-types";

/** A project, with its members. */
export function project<T = Project>(given: { key: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("project", "query project($key: String!) { project(key: $key) { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } }", given, options);
}

/** The project a repository belongs to. */
export function repoProject<T = Project>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoProject", "query repoProject($owner: String!, $repo: String!) { repoProject(owner: $owner, repo: $repo) { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } }", given, options);
}

/** Makes a project. */
export function projectCreate<T = Project>(given: { input: ProjectInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("projectCreate", "mutation projectCreate($input: ProjectInput!) { projectCreate(input: $input) { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } }", given, options);
}

/** Changes a project: what is left out stays, a null lead means nobody. */
export function projectEdit<T = Project>(given: { key: string; input: ProjectInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("projectEdit", "mutation projectEdit($key: String!, $input: ProjectInput!) { projectEdit(key: $key, input: $input) { id key name description color lead visibility archived created updated repos { owner name defaultBranch } permission states { id projectId name category color position } labels { id name color description } cycles { id projectId number name starts ends } counts { total open started } members { login role } } }", given, options);
}

/** Adds a person to a project, or changes what they may do. */
export function memberSet<T = boolean>(given: { key: string; login: string; input: MemberInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("memberSet", "mutation memberSet($key: String!, $login: String!, $input: MemberInput!) { memberSet(key: $key, login: $login, input: $input) }", given, options);
}

/** Takes a person out of a project. */
export function memberRemove<T = boolean>(given: { key: string; login: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("memberRemove", "mutation memberRemove($key: String!, $login: String!) { memberRemove(key: $key, login: $login) }", given, options);
}

/** Puts a repository in a project. */
export function projectRepoLink<T = boolean>(given: { key: string; owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("projectRepoLink", "mutation projectRepoLink($key: String!, $owner: String!, $repo: String!) { projectRepoLink(key: $key, owner: $owner, repo: $repo) }", given, options);
}

/** Takes a repository out of a project. */
export function projectRepoUnlink<T = boolean>(given: { key: string; owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("projectRepoUnlink", "mutation projectRepoUnlink($key: String!, $owner: String!, $repo: String!) { projectRepoUnlink(key: $key, owner: $owner, repo: $repo) }", given, options);
}
