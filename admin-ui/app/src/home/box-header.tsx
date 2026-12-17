import { DisplayMenu } from "@/components/preferences-menu";
import { StatusDot } from "@/components/ui/badge";
import { HelpLink } from "@/components/ui/help-link";
import { Separator } from "@/components/ui/separator";
import { formatUptime } from "@/lib/apps";
import { healthDot, healthWord, type BoxHealth } from "@/lib/box-status";
import { Rich, useT } from "@/lib/i18n-react";

/* The box's name, whether it answers and for how long: the Overview's
 * BoxName block, for a page that still asks for it. */
export function HomeHeader({
  hostName,
  uptimeSeconds,
  health,
  showThemeSwitch,
}: {
  hostName: string;
  uptimeSeconds: number | null;
  health: BoxHealth;
  showThemeSwitch: boolean;
}) {
  const t = useT();
  return (
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 animate-fade-in lg:col-span-2">
      <div className="min-w-0 flex-1">
        <h1
          data-testid="overview-box-name"
          className="numeric truncate text-[19px] leading-tight font-semibold text-ink"
        >
          {hostName}
        </h1>
        <p className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[12.5px] text-muted">
          <span className="inline-flex items-center gap-1.5">
            <StatusDot state={healthDot(health)} />
            {t(healthWord(health))}
          </span>
          {health === "down" && <HelpLink entry="cannot-reach-the-box" />}

          {uptimeSeconds !== null && uptimeSeconds >= 0 && (
            <>
              <Separator orientation="vertical" className="h-3" />
              <span>
                <Rich
                  k="home.header.up"
                  vars={{ uptime: <span className="numeric">{formatUptime(uptimeSeconds)}</span> }}
                />
              </span>
            </>
          )}
        </p>
      </div>

      {showThemeSwitch && <DisplayMenu />}
    </header>
  );
}
