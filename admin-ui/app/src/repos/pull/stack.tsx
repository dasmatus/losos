import { Link } from "react-router-dom";
import { Hint } from "@/components/hint";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Layers } from "@keyline-icons/react";
import type { Pull, Repo } from "../api";
import { gp } from "../paths";
import { ask } from "../questions";
import { useReadCard } from "../use-read";

/* The open pull requests this one builds on and those that build on it,
 * the lowest first. Nothing for one in no stack. */
export function StackList({ repo, pr }: { repo: Repo; pr: Pull }) {
  const t = useT();
  const o = repo.owner.login;
  const stack = useReadCard(ask.stack(o, repo.name, pr.number));
  if (stack === null || stack.length === 0) return null;
  return (
    <section className="flex flex-col gap-2" data-stack>
      <h3 className="flex items-center gap-1.5 text-[13px] font-semibold">
        <KeylineIcon icon={Layers} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        <Hint text={t("gitPulls.stackHint")}>
          <span>{t("gitPulls.stack")}</span>
        </Hint>
      </h3>
      <ol className="flex flex-col gap-0.5">
        {stack.map((p) => (
          <li key={p.number}>
            <Link
              to={gp(`/${o}/${repo.name}/pulls/${p.number}`)}
              aria-current={p.number === pr.number ? "page" : undefined}
              className={cn("flex gap-2 rounded-control px-2 py-1.5 text-[13px] text-ink hover:bg-sunk", p.number === pr.number && "bg-accent-wash font-medium")}
            >
              <span className="tabular-nums">{p.place}</span>
              <span className="min-w-0 break-words">
                {p.title} <span className="tabular-nums">#{p.number}</span>
              </span>
            </Link>
          </li>
        ))}
      </ol>
    </section>
  );
}
