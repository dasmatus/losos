/* Made by scripts/graph.ts from backend/src/forge/graph/schema/repos.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Collaborator, CollaboratorInput, NewRepoInput, Repo, RepoEditInput, RepoImportFindInput, RepoImportFound, RepoImportInput, RepoImportManyInput, RepoImportStarted, RepoSearch } from "./repos-types";

/** The caller's repositories, those shared with them and those open to the box. */
export function myRepos<T = Repo[]>(options: AskOptions = {}): Promise<T> {
  return repos.ask("myRepos", "query myRepos { myRepos { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", {}, options);
}

/** An account's repositories, as far as the caller may see them. */
export function accountRepos<T = Repo[]>(given: { login: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("accountRepos", "query accountRepos($login: String!) { accountRepos(login: $login) { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", given, options);
}

/** Repositories the caller may read with `q` in their name, owner or description. */
export function repoSearch<T = RepoSearch>(given: { q?: string | null; limit?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoSearch", "query repoSearch($q: String, $limit: Int) { repoSearch(q: $q, limit: $limit) { ok data { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } } }", given, options);
}

/** One repository. */
export function repo<T = Repo>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repo", "query repo($owner: String!, $repo: String!) { repo(owner: $owner, repo: $repo) { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", given, options);
}

/** The people a repository is shared with. */
export function collaborators<T = Collaborator[]>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("collaborators", "query collaborators($owner: String!, $repo: String!) { collaborators(owner: $owner, repo: $repo) { id login full_name email is_admin is_bot matrix_id created permission } }", given, options);
}

/** Makes a repository for the caller. */
export function repoCreate<T = Repo>(given: { input: NewRepoInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoCreate", "mutation repoCreate($input: NewRepoInput!) { repoCreate(input: $input) { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", given, options);
}

/** Makes a repository for the caller and brings one over from any address git can clone. From GitHub, GitLab, Forgejo, Gitea and Bitbucket, issues, pull requests, comments and the like come too, as far as the site has them. */
export function repoImport<T = Repo>(given: { input: RepoImportInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoImport", "mutation repoImport($input: RepoImportInput!) { repoImport(input: $input) { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", given, options);
}

/** What an address names: one repository, or a person or group with several. Nothing is brought over yet. */
export function repoImportFind<T = RepoImportFound>(given: { input: RepoImportFindInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoImportFind", "mutation repoImportFind($input: RepoImportFindInput!) { repoImportFind(input: $input) { site source profile repos { name source description private fork taken } } }", given, options);
}

/** Brings over several repositories of one person or group, one after another. */
export function repoImportMany<T = RepoImportStarted>(given: { input: RepoImportManyInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoImportMany", "mutation repoImportMany($input: RepoImportManyInput!) { repoImportMany(input: $input) { repos { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } left { name why } } }", given, options);
}

/** Changes a repository; what is left out stays. */
export function repoEdit<T = Repo>(given: { owner: string; repo: string; input: RepoEditInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoEdit", "mutation repoEdit($owner: String!, $repo: String!, $input: RepoEditInput!) { repoEdit(owner: $owner, repo: $repo, input: $input) { id owner { login is_bot full_name } name full_name description private visibility default_branch ai_review chat_room chat_via importing { source site phase count trouble } empty fork parent_id html_url clone_url created updated permission permissions { admin push pull } } }", given, options);
}

/** Deletes a repository, its wiki and its issues. */
export function repoDelete<T = boolean>(given: { owner: string; repo: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("repoDelete", "mutation repoDelete($owner: String!, $repo: String!) { repoDelete(owner: $owner, repo: $repo) }", given, options);
}

/** Shares a repository with a person, or changes what they may do. */
export function collaboratorSet<T = boolean>(given: { owner: string; repo: string; login: string; input?: CollaboratorInput | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("collaboratorSet", "mutation collaboratorSet($owner: String!, $repo: String!, $login: String!, $input: CollaboratorInput) { collaboratorSet(owner: $owner, repo: $repo, login: $login, input: $input) }", given, options);
}

/** Stops sharing a repository with a person. */
export function collaboratorRemove<T = boolean>(given: { owner: string; repo: string; login: string }, options: AskOptions = {}): Promise<T> {
  return repos.ask("collaboratorRemove", "mutation collaboratorRemove($owner: String!, $repo: String!, $login: String!) { collaboratorRemove(owner: $owner, repo: $repo, login: $login) }", given, options);
}
