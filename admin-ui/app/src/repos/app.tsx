import * as React from "react";
import { Navigate, Route, Routes, useLocation, useParams } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { GitError } from "./api";
import { ErrorAlert, Loading, NotFound } from "./parts";
import { BranchesView, CommitsView } from "./history";
import { CodeView } from "./code";
import { CompareView } from "./compare";
import { PullView } from "./pull";
import { PullsView } from "./pulls";
import { RepoList } from "./repos";
import { useLoad } from "./store";
import { SettingsView } from "./settings";
import { tracker } from "./tracker/api";
import { IssuesRoot } from "./tracker/screen";
import { useTracker } from "./tracker/store";
import { WorktreesView } from "./worktrees";
import { gp, reposPathname } from "./paths";
import { useGitSignedOut } from "./session";
import { GitRepoNav } from "./nav";

/* LosOS Repos at /git/: the person's repositories in the browser. The list
 * of repositories, and per repository its code, pull requests with their
 * review, history, branches and the worktrees that push to it, and the
 * issues of every repository and project at /git/issues (tracker/). Its data is
 * LosOS Repos's own API at /git/api/v1/, which nginx names the person to
 * when they are signed in to LosOS Login (modules/containers.nix). Someone
 * who is not is a visitor: they read the public repositories and get a
 * Sign in button. With `losos.repos.site.requireSignIn` nginx sends them to
 * LosOS Login before the page loads.
 *
 * Someone of another box signs in with their chat address instead: this
 * page sends them to their own box's chat (`/chat/vouch`), which asks
 * them, and comes back here with a token their chat server vouches for
 * (`#chat-token=…&chat-server=…`). LosOS Repos checks it with that server and
 * hands back a token of its own (backend/src/forge/matrix.rs). */

/* LosOS Repos as a lazy screen of the main SPA at /git (src/App.tsx), inside
 * the same shell. The session, the places and sign-in live in session.tsx
 * so the main sidebar can draw them. Routes below are nested under
 * `<Route path="/repos/*">`; every link is `/git`-prefixed (paths.ts `gp`). */
export function GitApp() {
  return <GitShell />;
}

function GitShell() {
  const signedOut = useGitSignedOut();
  // The issues lay a list and an issue side by side, as Mail does: they
  // take the width of the screen. `pathname` names the address on the box;
  // Git's own paths drop the `/git` base.
  const local = reposPathname(useLocation().pathname);
  const wide = local.startsWith("/issues");
  if (signedOut) return <SignedOut />;
  return (
    <div className={cn("mx-auto w-full px-4 pt-5 pb-12 sm:px-6", wide ? "max-w-[100rem]" : "max-w-6xl")}>
      <GitRepoNav />
      <main className="min-w-0">
        <Routes>
          <Route path="/" element={<RepoList />} />
          <Route path="/issues/*" element={<IssuesRoot />} />
          <Route path="/:owner/:repo/issues" element={<RepoIssues />} />
          <Route path="/:owner/:repo" element={<CodeView />} />
          <Route path="/:owner/:repo/tree/*" element={<CodeView />} />
          <Route path="/:owner/:repo/blob/*" element={<CodeView file />} />
          <Route path="/:owner/:repo/pulls" element={<PullsView />} />
          <Route path="/:owner/:repo/pulls/:number" element={<PullView tab="conversation" />} />
          <Route path="/:owner/:repo/pulls/:number/commits" element={<PullView tab="commits" />} />
          <Route path="/:owner/:repo/pulls/:number/files" element={<PullView tab="files" />} />
          <Route path="/:owner/:repo/compare" element={<CompareView />} />
          <Route path="/:owner/:repo/commits" element={<CommitsView />} />
          <Route path="/:owner/:repo/branches" element={<BranchesView />} />
          <Route path="/:owner/:repo/worktrees" element={<WorktreesView />} />
          <Route path="/:owner/:repo/settings" element={<SettingsView />} />
          <Route path="*" element={<NotFound />} />
        </Routes>
      </main>
    </div>
  );
}

/** A repository's issues are its project's: found, or made on first ask
 *  by someone who may write the repository. */
function RepoIssues() {
  const t = useT();
  const { owner = "", repo = "" } = useParams();
  const { reloadHome } = useTracker();
  const project = useLoad((signal) => tracker.repoProject(owner, repo, signal), [owner, repo]);
  React.useEffect(() => {
    if (project.data !== null) reloadHome();
  }, [project.data, reloadHome]);
  if (project.data !== null) return <Navigate to={gp(`/issues/p/${project.data.key}`)} replace />;
  if (project.error !== null) {
    return project.error instanceof GitError && project.error.status === 404 ? (
      <Empty className="mt-10">
        <EmptyHeader>
          <EmptyTitle>{t("tracker.repo.none")}</EmptyTitle>
          <EmptyDescription>{t("tracker.repo.noneBody")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    ) : (
      <ErrorAlert error={project.error} />
    );
  }
  return <Loading rows={4} />;
}

function SignedOut() {
  const t = useT();
  return (
    <Empty className="mx-auto mt-16 min-h-72 max-w-lg">
      <EmptyHeader>
        <EmptyTitle>{t("git.signedOut.title")}</EmptyTitle>
        <EmptyDescription>{t("git.signedOut.body")}</EmptyDescription>
      </EmptyHeader>
      <Button onClick={() => window.location.reload()}>{t("git.signedOut.again")}</Button>
    </Empty>
  );
}
