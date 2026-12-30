import { Badge } from "@/components/ui/badge";
import { useT } from "@/lib/i18n-react";
import type { Issue } from "./api";
import { WithRepo } from "./parts";
import { PullList } from "./pull-list/page";
import { isDraft } from "./talk-api";

/* A repository's pull requests (pull-list/), and the badge that says how
 * one stands. */

export function PullsView() {
  return <WithRepo>{(repo) => <PullList repo={repo} />}</WithRepo>;
}

export function PullState({ pull }: { pull: Pick<Issue, "state" | "pull_request"> & { merged?: boolean } }) {
  const t = useT();
  const merged = pull.merged ?? pull.pull_request?.merged ?? false;
  if (merged) return <Badge variant="local">{t("git.pull.merged")}</Badge>;
  if (pull.state === "closed") return <Badge variant="neutral">{t("git.pull.closed")}</Badge>;
  if (isDraft(pull)) return <Badge variant="outline" className="text-ink">{t("gitTalk.draft.badge")}</Badge>;
  return <Badge variant="ok">{t("git.pull.open")}</Badge>;
}
