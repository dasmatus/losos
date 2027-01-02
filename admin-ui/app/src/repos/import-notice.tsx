import * as React from "react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import type { RepoImport } from "@/graph/repos/repos-types";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert as AlertIcon, LoaderCircle } from "@keyline-icons/react";
import type { Repo } from "./api";
import { ask } from "./questions";
import { reread, rereadShown } from "./use-read";

/** What the import is at, in words. */
function phaseWords(phase: string): MessageKey {
  switch (phase) {
    case "code":
    case "issues":
    case "pulls":
    case "comments":
    case "checks":
      return `gitImport.phase.${phase}`;
    default:
      return "gitImport.phase.waiting";
  }
}

/** Why it stopped, in words. */
function troubleWords(trouble: string | null): MessageKey {
  switch (trouble) {
    case "missing":
    case "token":
    case "limit":
    case "network":
    case "restart":
      return `gitImport.trouble.${trouble}`;
    default:
      return "gitImport.trouble.box";
  }
}

/** Above every page of a repository that is still coming over:
 *  how far it is, asked every few seconds, or why it stopped. */
export function ImportNotice({ repo }: { repo: Repo }) {
  const { login } = repo.owner;
  const phase = repo.importing?.phase ?? "here";
  const drawn = React.useRef(phase);
  // The page was drawn before what this phase brought had come.
  React.useEffect(() => {
    if (drawn.current === phase) return;
    drawn.current = phase;
    rereadShown(login, repo.name);
  }, [phase, login, repo.name]);
  return repo.importing == null ? null : <Progress repo={repo} progress={repo.importing} />;
}

function Progress({ repo, progress }: { repo: Repo; progress: RepoImport }) {
  const t = useT();
  const stopped = progress.phase === "failed";
  const { login } = repo.owner;
  React.useEffect(() => {
    if (stopped) return;
    const timer = window.setInterval(() => reread(ask.repo(login, repo.name)), 3000);
    return () => window.clearInterval(timer);
  }, [stopped, login, repo.name]);
  if (stopped) {
    return (
      <Alert variant="crit" data-import="failed">
        <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        <AlertTitle>{t("gitImport.stopped", { source: progress.source })}</AlertTitle>
        <AlertDescription>
          {t(troubleWords(progress.trouble), { site: progress.site })} {t("gitImport.again")}
        </AlertDescription>
      </Alert>
    );
  }
  const words = [t(phaseWords(progress.phase)), progress.count > 0 ? t("gitImport.count", { count: progress.count }) : null];
  return (
    <Alert data-import={progress.phase} aria-live="polite">
      <KeylineIcon icon={LoaderCircle} strokeWidth={1.5} color="currentColor" className="animate-spin-slow" aria-hidden="true" />
      <AlertTitle>{t("gitImport.from", { source: progress.source })}</AlertTitle>
      <AlertDescription className="tabular-nums">{words.filter((part) => part !== null).join(" · ")}</AlertDescription>
    </Alert>
  );
}
