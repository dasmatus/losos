import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { git, type AiReview, type Pull, type Repo } from "../api";
import { useLoad } from "../store";

/** How far the AI reviewer has got with this pull request, as one line, or
 *  null. While it works it asks again every few seconds. */
export function useBotProgress(repo: Repo, pr: Pull, isBot: boolean): { state: AiReview["state"]; line: string } | null {
  const t = useT();
  const status = useLoad(
    (signal) => (isBot ? git.aiReview(repo.owner.login, repo.name, pr.number, signal).catch(() => null) : Promise.resolve(null)),
    [repo.owner.login, repo.name, pr.number, pr.head.sha, isBot],
  );
  const busy = status.data?.state === "queued" || status.data?.state === "reviewing";
  const { reload } = status;
  React.useEffect(() => {
    if (!busy) return;
    const id = window.setInterval(reload, 4000);
    return () => window.clearInterval(id);
  }, [busy, reload]);
  const s = status.data;
  if (s === null) return null;
  const line = ((): string | null => {
    switch (s.state) {
      case "queued":
        return t("git.bot.queued");
      case "reviewing":
        return t("git.bot.reviewing", { done: s.filesDone, total: s.filesTotal });
      case "done":
        return s.ahead > 0 ? t("git.bot.behind", { count: s.ahead }) : t("git.bot.done");
      case "failed":
        return t("git.bot.failed", { error: s.error ?? "" });
      case "off":
      case "unavailable":
        return t("git.bot.off");
      default:
        return null;
    }
  })();
  return line === null ? null : { state: s.state, line };
}
