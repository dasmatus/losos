import { Hint } from "@/components/hint";
import type { CheckCounts, StackPlace } from "@/graph/repos/pull-lists-types";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { CircleAlert, CircleCheck, CircleMinus, CircleSlash, CircleX, Clock, Eye, Layers } from "@keyline-icons/react";

/* The small facts under a pull request's title: its checks, where its
 * review stands and its place in a stack. Each explains itself in a
 * tooltip. */

/** An icon with its words, `tone` colouring the icon alone. */
export function Mark({ icon, tone, text, hint, name }: { icon: IconComponent; tone?: string; text: string; hint?: string; name: string }) {
  const body = (
    <span className="inline-flex items-center gap-1 tabular-nums" data-mark={name}>
      <KeylineIcon icon={icon} size={14} strokeWidth={1.7} color="currentColor" className={cn("shrink-0", tone)} aria-hidden="true" />
      {text}
    </span>
  );
  return hint === undefined ? body : <Hint text={hint}>{body}</Hint>;
}

/** The ways a check ends, the one that matters most first. */
export type Outcome = "failure" | "pending" | "cancelled" | "success" | "skipped";

export function outcomes(): Outcome[] {
  return ["failure", "pending", "cancelled", "success", "skipped"];
}

/** A cancelled check did not fail, so it is not red. */
export function checksLook(state: string): { icon: IconComponent; tone: string } {
  if (state === "failure") return { icon: CircleX, tone: "text-crit" };
  if (state === "pending") return { icon: Clock, tone: "text-warn" };
  if (state === "success") return { icon: CircleCheck, tone: "text-ok" };
  return { icon: state === "cancelled" ? CircleSlash : CircleMinus, tone: "text-ink" };
}

export function ChecksMark({ checks }: { checks: CheckCounts }) {
  const t = useT();
  const each = outcomes()
    .filter((o) => o !== "success" && checks[o] > 0)
    .map((o) => `${t(`gitPulls.checks.${o}`)} ${checks[o]}`);
  const about = [t("gitPulls.checks.of", { passed: checks.success, total: checks.total }), ...each].join(" · ");
  return <Mark name="checks" {...checksLook(checks.state)} text={`${checks.success}/${checks.total}`} hint={about} />;
}

export function StackMark({ stack }: { stack: StackPlace }) {
  const t = useT();
  return <Mark name="stack" icon={Layers} text={`${stack.place}/${stack.size}`} hint={t("gitPulls.place", { place: stack.place, size: stack.size })} />;
}

/** The words of where a review stands, if this page knows the state. */
export function reviewName(state: string): MessageKey | null {
  if (state === "approved" || state === "changes_requested" || state === "requested") return `gitPulls.review.${state}`;
  return null;
}

export function ReviewMark({ state }: { state: string }) {
  const t = useT();
  const words = reviewName(state);
  if (words === null) return null;
  const look = state === "approved" ? { icon: CircleCheck, tone: "text-ok" } : state === "requested" ? { icon: Eye } : { icon: CircleAlert, tone: "text-crit" };
  return <Mark name="review" {...look} text={t(words)} />;
}
