import { KeylineIcon } from "@/lib/icon";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import type { EdgeProxy } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Alert, BadgeCheck, X } from "@keyline-icons/react";

/* Whether an edge gateway proved trusted: a sign whose tooltip says why, and
 * the same in one word. */

type SignKind = "trusted" | "warning" | "disabled";

function signOf(edge: EdgeProxy): SignKind {
  if (edge.gateway?.state === "disabled") return "disabled";
  return edge.official ? "trusted" : "warning";
}

export function EdgeSign({ edge }: { edge: EdgeProxy }) {
  const t = useT();
  const kind = signOf(edge);
  const g = edge.gateway;
  const label =
    g?.state === "trusted"
      ? t("panes.mesh.edge.officialTip", { owner: g.owner, image: g.image })
      : g?.state === "disabled"
        ? t("panes.mesh.edge.disabledTip", { reason: g.reason })
        : g?.state === "refused"
          ? t("panes.mesh.edge.refusedTip", { reason: g.reason })
          : t("panes.mesh.edge.companyTip");
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <button
            type="button"
            aria-label={label}
            data-edge-sign={kind === "trusted" ? "official" : kind}
            className={cn(
              "inline-flex size-5 shrink-0 items-center justify-center rounded-full align-middle",
              "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
              kind === "trusted" ? "text-ok" : kind === "disabled" ? "text-danger" : "text-warn",
            )}
          />
        }
      >
        <KeylineIcon
          icon={kind === "trusted" ? BadgeCheck : kind === "disabled" ? X : Alert}
          size={16}
          strokeWidth={2}
        />
      </TooltipTrigger>
      <TooltipContent side="top" align="start" className="max-w-[22rem] whitespace-pre-line">
        {label}
      </TooltipContent>
    </Tooltip>
  );
}

export function trustedWord(t: ReturnType<typeof useT>, edge: EdgeProxy): string {
  return t(signOf(edge) === "trusted" ? "panes.mesh.edge.trusted" : "panes.mesh.edge.unverified");
}
