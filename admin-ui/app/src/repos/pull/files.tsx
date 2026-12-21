import * as React from "react";
import { Hint } from "@/components/hint";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { git, GitError, type NewLine, type Pull, type Repo, type ReviewEvent } from "../api";
import { DiffFiles, type ReviewHooks } from "../diff";
import { short } from "../format";
import { CommitTable } from "../history";
import { ErrorAlert, failed, Loading } from "../parts";
import { useLoad, useMe } from "../store";

export function PullCommits({ repo, pr }: { repo: Repo; pr: Pull }) {
  const commits = useLoad((signal) => git.pullCommits(repo.owner.login, repo.name, pr.number, signal), [repo.owner.login, repo.name, pr.number, pr.head.sha]);
  if (commits.error !== null) return <ErrorAlert error={commits.error} />;
  if (commits.data === null) return <Loading />;
  return <CommitTable commits={commits.data} />;
}

type PanelProps = { repo: Repo; pr: Pull; pending: readonly NewLine[]; clearPending: () => void; reload: () => void };

export function FilesTab(props: PanelProps & { hooks: ReviewHooks }) {
  const { repo, pr, hooks } = props;
  const files = useLoad((signal) => git.pullFiles(repo.owner.login, repo.name, pr.number, signal), [repo.owner.login, repo.name, pr.number, pr.head.sha]);
  return (
    <div className="flex flex-col gap-4">
      {hooks.canComment && pr.state === "open" && <ReviewPanel {...props} />}
      {files.error !== null ? <ErrorAlert error={files.error} /> : files.data === null ? <Loading rows={6} /> : <DiffFiles files={files.data} review={hooks} />}
    </div>
  );
}

/* Sends a review: a summary, the line comments waiting, and a verdict. How
 * it works and which commit it is for are the tooltip of its title. */
function ReviewPanel({ repo, pr, pending, clearPending, reload }: PanelProps) {
  const t = useT();
  const me = useMe();
  const own = me !== null && me.login === pr.user.login;
  const [event, setEvent] = React.useState<ReviewEvent>("COMMENT");
  const [body, setBody] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const choices: { id: ReviewEvent; label: MessageKey; ok: boolean }[] = [
    { id: "COMMENT", label: "git.review.kind.comment", ok: true },
    { id: "APPROVE", label: "git.review.kind.approve", ok: !own },
    { id: "REQUEST_CHANGES", label: "git.review.kind.changes", ok: !own },
  ];
  const empty = body.trim() === "" && pending.length === 0 && event !== "APPROVE";
  const about = [t("git.review.hint"), t("git.review.at", { sha: short(pr.head.sha) }), own ? t("git.review.ownPull") : null].filter((x) => x !== null).join(" ");
  const send = () => {
    setBusy(true);
    git.review(repo.owner.login, repo.name, pr.number, { event, body: body.trim(), commit_id: pr.head.sha, comments: [...pending] }).then(
      () => {
        setBusy(false);
        setBody("");
        clearPending();
        toast.success(t("git.review.sent"));
        reload();
      },
      (err: unknown) => {
        setBusy(false);
        failed(t("git.review.failed"), err);
        if (err instanceof GitError && err.status === 409) reload();
      },
    );
  };
  return (
    <section className="flex flex-col gap-3 rounded-card border border-line bg-surface p-4" data-review-panel>
      <div className="flex flex-wrap items-center gap-2">
        <Hint text={about}>
          <h3 className="text-[14px] font-semibold">{t("git.review.title")}</h3>
        </Hint>
        {pending.length > 0 && <Badge variant="local">{t("git.review.pendingCount", { count: pending.length })}</Badge>}
      </div>
      <Textarea rows={3} value={body} onChange={(e) => setBody(e.target.value)} aria-label={t("git.review.summary")} placeholder={t("git.review.summaryPlaceholder")} />
      <div className="flex flex-wrap items-center gap-3">
        <ToggleGroup value={event} onValueChange={(v) => setEvent(v as ReviewEvent)} aria-label={t("git.review.kind")}>
          {choices.map((c) => (
            <ToggleGroupItem key={c.id} value={c.id} disabled={!c.ok}>
              {t(c.label)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
        <Button className="ml-auto" disabled={busy || empty} data-submit-review onClick={send}>
          {t("git.review.submit")}
        </Button>
      </div>
    </section>
  );
}
