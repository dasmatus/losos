import { Link, useLocation } from "react-router-dom";
import { buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { MessageKey } from "@/lib/i18n";
import { git } from "./api";
import { gp, reposPathname } from "./paths";
import { useLoad } from "./store";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { Code, GitBranch, GitCommitHorizontal, GitPullRequest, Laptop, LibraryBig, ListTodo, Settings } from "@keyline-icons/react";

/* In-page tabs for the repository the route names. Global Git destinations
 * (repositories, issues, inbox) live in the main sidebar. */

interface Place {
  to: string;
  label: MessageKey;
  icon: IconComponent;
  also?: string[];
}

function repoPlaces(base: string, admin: boolean): Place[] {
  const places: Place[] = [
    { to: base, label: "git.nav.code", icon: Code, also: [`${base}/tree`, `${base}/blob`] },
    { to: `${base}/issues`, label: "git.nav.issues", icon: ListTodo },
    { to: `${base}/pulls`, label: "git.nav.pulls", icon: GitPullRequest, also: [`${base}/compare`] },
    { to: `${base}/commits`, label: "git.nav.commits", icon: GitCommitHorizontal },
    { to: `${base}/branches`, label: "git.nav.branches", icon: GitBranch },
    { to: `${base}/worktrees`, label: "git.nav.worktrees", icon: Laptop },
  ];
  if (admin) places.push({ to: `${base}/settings`, label: "git.nav.settings", icon: Settings });
  return places;
}

export function GitRepoNav() {
  const t = useT();
  const pathname = reposPathname(useLocation().pathname);
  const parts = pathname.split("/").filter((p) => p !== "");
  const inIssues = parts[0] === "issues";
  const inRepo = parts.length >= 2 && !inIssues;
  const base = inRepo ? `/${parts[0]}/${parts[1]}` : null;
  const repo = useLoad(
    (signal) => (inRepo ? git.repo(parts[0] ?? "", parts[1] ?? "", signal).catch(() => null) : Promise.resolve(null)),
    [parts[0], parts[1], inRepo],
  );
  if (base === null) return null;
  const places = repoPlaces(base, repo.data?.permissions.admin === true);
  const lit = (p: Place) =>
    p.to === base
      ? pathname === base || (p.also ?? []).some((a) => pathname.startsWith(a))
      : pathname === p.to || pathname.startsWith(`${p.to}/`) || (p.also ?? []).some((a) => pathname.startsWith(a));
  const current = places.find(lit);

  return (
    <nav aria-label={t("git.nav.label")} className="flex flex-wrap items-center gap-1 pb-4" data-testid="git-repo-nav">
      {places.map((p) => {
        const active = current === p;
        return (
          <Link
            key={p.to}
            to={gp(p.to)}
            aria-current={active ? "page" : undefined}
            data-active={active ? "" : undefined}
            className={buttonVariants({ variant: active ? "secondary" : "ghost", size: "sm" })}
          >
            <KeylineIcon icon={p.icon} size={13} strokeWidth={1.5} color="currentColor" />
            {t(p.label)}
          </Link>
        );
      })}
      <a
        href={`/wiki${base}/`}
        data-repo-wiki
        className={cn(
          "inline-flex items-center gap-1.5 rounded-control px-2.5 py-1.5 text-[13px] text-muted hover:bg-sunk",
        )}
      >
        <KeylineIcon icon={LibraryBig} size={13} strokeWidth={1.5} color="currentColor" />
        {t("git.nav.wiki")}
      </a>
    </nav>
  );
}
