import * as React from "react";
import { Link } from "react-router-dom";
import { HelpLink } from "@/components/ui/help-link";
import { logsPath } from "@/lib/api";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Alert, Lock } from "@keyline-icons/react";

/* What Settings says over a pane, or in place of one. */

/* The shell puts its own unlock dialog over the page when the token is gone,
 * so this is what is behind it, and what remains if the dialog is ever made
 * dismissible. No pane is drawn, and nothing is asked of the box. */
export function LockedNotice() {
  const t = useT();
  return (
    <Notice icon={Lock} tone="muted">
      {t("settings.notice.locked")}
    </Notice>
  );
}

export function LoadErrorNotice({ message }: { message: string }) {
  const t = useT();
  return (
    <Notice icon={Alert} tone="crit">
      {t("settings.notice.loadError", { message })}
      {/* Settings › Logs reads the journal apart from lososd, so it says why
          while the rest of the page cannot. */}
      <Link to={logsPath("lososd")} className="ml-2 font-medium underline-offset-4 hover:underline">
        {t("logs.seeLogs")}
      </Link>
      <HelpLink entry="cannot-reach-the-box" className="ml-2" />
    </Notice>
  );
}

function Notice({
  icon,
  tone,
  children,
}: {
  icon: IconComponent;
  tone: "muted" | "crit";
  children: React.ReactNode;
}) {
  return (
    <div
      role={tone === "crit" ? "alert" : undefined}
      className={cn(
        "animate-fade-in mb-4 flex items-start gap-2.5 rounded-card border p-3",
        "text-[13px] leading-snug",
        tone === "crit" ? "border-crit/35 bg-crit/8 text-crit" : "border-line bg-sunk text-muted",
      )}
    >
      <KeylineIcon
        icon={icon}
        size={17}
        strokeWidth={1.5}
        color="currentColor"
        className="mt-px shrink-0"
        aria-hidden="true"
      />
      <p className="min-w-0 flex-1">{children}</p>
    </div>
  );
}
