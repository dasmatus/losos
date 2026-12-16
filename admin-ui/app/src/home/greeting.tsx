import { DisplayMenu } from "@/components/preferences-menu";
import { HelpLink } from "@/components/ui/help-link";
import { StatusDot } from "@/components/ui/badge";
import { useMe } from "@/lib/api";
import { healthDot, healthWord, type BoxHealth } from "@/lib/box-status";
import { useT } from "@/lib/i18n-react";

/* The top of the Overview: good morning by the person's own clock and
 * their name, a question about the day, and under it the box's name and whether it answers. */
export function Greeting({
  hostName,
  health,
  showThemeSwitch,
}: {
  hostName: string;
  health: BoxHealth;
  showThemeSwitch: boolean;
}) {
  const t = useT();
  const me = useMe();
  const name = me?.displayName?.trim() || me?.name || "";
  const hour = new Date().getHours();
  const part = hour < 5 ? "hello" : hour < 12 ? "morning" : hour < 18 ? "afternoon" : hour < 22 ? "evening" : "hello";
  return (
    <header className="flex flex-wrap items-end gap-x-4 gap-y-2 animate-fade-in lg:col-span-2">
      <div className="min-w-0 flex-1">
        <h1 data-testid="overview-greeting" className="text-[26px] leading-tight font-semibold tracking-tight text-ink">
          {name === "" ? t(`home.greeting.${part}`) : t(`home.greeting.${part}.named`, { name })}
        </h1>
        <p data-testid="overview-question" className="mt-1 text-[17px] leading-snug text-ink">
          {t("home.greeting.question")}
        </p>
        <p className="mt-1 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[12.5px] text-muted">
          <span data-testid="overview-box-name" className="numeric font-medium text-ink">
            {hostName}
          </span>
          <span className="inline-flex items-center gap-1.5">
            <StatusDot state={healthDot(health)} />
            {t(healthWord(health))}
          </span>
          {health === "down" && <HelpLink entry="cannot-reach-the-box" />}
        </p>
      </div>
      {showThemeSwitch && <DisplayMenu />}
    </header>
  );
}
