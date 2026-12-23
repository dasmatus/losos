import { AppActionsSlot } from "@/components/app-slots";
import { DisplayMenu } from "@/components/preferences-menu";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";

/* The top of the Overview: good morning by the person's own clock and
 * their name, and a question about the day. The box's name and whether it
 * answers are the sidebar's. */
export function Greeting({ showThemeSwitch }: { showThemeSwitch: boolean }) {
  const t = useT();
  const me = useMe();
  const name = me?.displayName?.trim() || me?.name || "";
  const hour = new Date().getHours();
  const part = hour < 5 ? "hello" : hour < 12 ? "morning" : hour < 18 ? "afternoon" : hour < 22 ? "evening" : "hello";
  return (
    <>
      <header className="flex flex-wrap items-end gap-x-4 gap-y-2 animate-fade-in lg:col-span-2">
        <div className="min-w-0 flex-1">
          <h1 data-testid="overview-greeting" className="text-[26px] leading-tight font-semibold tracking-tight text-ink">
            {name === "" ? t(`home.greeting.${part}`) : t(`home.greeting.${part}.named`, { name })}
          </h1>
          <p data-testid="overview-question" className="mt-1 text-[17px] leading-snug text-ink">
            {t("home.greeting.question")}
          </p>
        </div>
        {showThemeSwitch && <DisplayMenu />}
      </header>
      <AppActionsSlot />
    </>
  );
}
