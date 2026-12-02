import { Link, useLocation } from "react-router-dom";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  CodeIcon,
  GitBranchIcon,
  GitCommitIcon,
  GitPullRequestIcon,
  LaptopIcon,
  LibraryIcon,
  Settings02Icon,
  Task01Icon,
} from "@hugeicons/core-free-icons";
import { buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { MessageKey } from "@/lib/i18n";
import { git } from "./api";
import { gp, gitPathname } from "./paths";
import { useLoad } from "./store";

/* In-page tabs for the repository the route names. Global Git destinations
 * (repositories, issues, inbox) live in the main sidebar. */

interface Place {
  to: string;
  label: MessageKey;
  icon: IconSvgElement;
  also?: string[];
}

function repoPlaces(base: string, admin: boolean): Place[] {
  const places: Place[] = [
    { to: base, label: "git.nav.code", icon: CodeIcon, also: [`${base}/tree`, `${base}/blob`] },
    { to: `${base}/issues`, label: "git.nav.issues", icon: Task01Icon },
    { to: `${base}/pulls`, label: "git.nav.pulls", icon: GitPullRequestIcon, also: [`${base}/compare`] },
    { to: `${base}/commits`, label: "git.nav.commits", icon: GitCommitIcon },
    { to: `${base}/branches`, label: "git.nav.branches", icon: GitBranchIcon },
    { to: `${base}/worktrees`, label: "git.nav.worktrees", icon: LaptopIcon },
  ];
  if (admin) places.push({ to: `${base}/settings`, label: "git.nav.settings", icon: Settings02Icon });
  return places;
}

export function GitRepoNav() {
  const t = useT();
  const pathname = gitPathname(useLocation().pathname);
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
            <HugeiconsIcon icon={p.icon} size={13} strokeWidth={1.5} color="currentColor" />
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
        <HugeiconsIcon icon={LibraryIcon} size={13} strokeWidth={1.5} color="currentColor" />
        {t("git.nav.wiki")}
      </a>
    </nav>
  );
}
