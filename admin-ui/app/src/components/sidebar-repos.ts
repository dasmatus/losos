import { BookOpen, GitBranch, Inbox, ListTodo, Plus, Users } from "@keyline-icons/react";
import type { LinkEntry } from "@/components/app-sidebar";

/* The Repos entry of the sidebar and which of its leaves is current.
 * New board makes a tracker project with no repository behind it. */
export function reposEntry(): LinkEntry {
  return {
    kind: "link",
    key: "git",
    to: "/repos",
    label: "shell.nav.git",
    icon: GitBranch,
    children: [
      { kind: "link", key: "git-repos", to: "/repos", label: "git.nav.repos", icon: BookOpen },
      { kind: "link", key: "git-invited", to: "/repos/invited", label: "git.invited.title", icon: Users },
      { kind: "link", key: "git-issues", to: "/repos/issues", label: "git.nav.issues", icon: ListTodo },
      { kind: "link", key: "git-inbox", to: "/repos/issues/inbox", label: "tracker.nav.inbox", icon: Inbox },
      { kind: "link", key: "git-all", to: "/repos/issues/all", label: "tracker.nav.all", icon: ListTodo },
      { kind: "link", key: "git-new-board", to: "/repos/issues/new-project?board", label: "tracker.board.new", icon: Plus },
    ],
  };
}

/* Whether a Repos leaf is the current page, or undefined for any other
 * entry. The fold itself never is: Repositories marks `/repos` and a
 * repository, so the parent and the child are never both filled. */
export function reposCurrent(key: string, path: string): boolean | undefined {
  if (key === "git") return false;
  if (key === "git-invited") return path === "/repos/invited";
  if (key === "git-repos") {
    return path === "/repos" || (path.startsWith("/repos/") && path !== "/repos/invited" && !path.startsWith("/repos/issues"));
  }
  if (key === "git-issues") {
    return path === "/repos/issues" || path.startsWith("/repos/issues/p/") || path.startsWith("/repos/issues/views/");
  }
  if (key === "git-new-board") return path === "/repos/issues/new-project";
  return undefined;
}
