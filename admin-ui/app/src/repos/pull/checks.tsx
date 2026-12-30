import { Hint } from "@/components/hint";
import { StatusDot, type DotState } from "@/components/ui/badge";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { type Checks, type Pull, type Repo } from "../api";
import { ask } from "../questions";
import { useReadCard } from "../use-read";

/* A check state's dot and its words. */
function checkLook(state: Checks["state"]): { dot: DotState; key: MessageKey } {
  if (state === "success") return { dot: "ok", key: "git.checks.success" };
  if (state === "pending") return { dot: "pending", key: "git.checks.pending" };
  return { dot: "crit", key: state === "failure" ? "git.checks.failure" : "git.checks.error" };
}

/* The commit statuses on the head commit; each one's description is the
 * tooltip of its name. */
export function ChecksBox({ repo, pr }: { repo: Repo; pr: Pull }) {
  return pr.head.sha === null ? null : <ChecksOf repo={repo} sha={pr.head.sha} />;
}

function ChecksOf({ repo, sha }: { repo: Repo; sha: string }) {
  const t = useT();
  const c = useReadCard(ask.checks(repo.owner.login, repo.name, sha));
  if (c === null || c.statuses.length === 0) return null;
  return (
    <section className="flex flex-col gap-2 rounded-card border border-line bg-surface px-4 py-3" data-checks>
      <h3 className="flex items-center gap-2 text-[13px] font-semibold">
        <StatusDot state={checkLook(c.state).dot} />
        {t(checkLook(c.state).key)}
      </h3>
      <ul className="flex flex-col gap-1.5">
        {c.statuses.map((s) => (
          <li key={s.context} className="flex flex-wrap items-center gap-2 text-[12.5px]">
            <StatusDot state={checkLook(s.state).dot} />
            {s.description === "" ? (
              <span className="font-medium text-ink">{s.context}</span>
            ) : (
              <Hint text={s.description}>
                <span className="font-medium text-ink">{s.context}</span>
              </Hint>
            )}
            {s.targetUrl !== null && s.targetUrl !== "" && (
              <a href={s.targetUrl} className="ml-auto text-accent hover:underline" rel="noreferrer noopener">
                {t("git.checks.details")}
              </a>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
