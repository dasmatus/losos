/* The browser install progress page: which box, what it is doing and for how
 * long, what the person has to know, and the installer's log. */

import { useT } from "@/lib/i18n-react";
import type { MessageKey } from "@/lib/i18n";
import { logoFor } from "@/lib/logo";
import { Hint } from "@/components/hint";
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { LanguagePicker } from "@/components/ui/language-picker";
import { Separator } from "@/components/ui/separator";
import { Spinner } from "@/components/ui/spinner";
import { ThemeToggle } from "@/components/ui/theme-toggle";
import { formatElapsed } from "./elapsed";
import { LogViewer } from "./log-viewer";
import { Notices } from "./notices";
import { StepList } from "./step-list";
import { useInstallWatch } from "./use-install-watch";
import { ConnectionState, InstallStatus, type WatchSnapshot } from "./types";

function titleKey(snapshot: WatchSnapshot | null): MessageKey {
  if (snapshot?.status === InstallStatus.Succeeded) return "installWatch.title.installed";
  if (snapshot?.status === InstallStatus.Failed) return "installWatch.title.failed";
  return "installWatch.title";
}

/** The box and its drives, as one line under the title. */
function Target({ snapshot }: { snapshot: WatchSnapshot }) {
  const t = useT();
  const { hostName: host, drives } = snapshot;
  return (
    <p className="mt-0.5 text-[13px] break-words">
      {drives.length === 0 ? host : t("installWatch.target", { host, drives: drives.join(", ") })}
    </p>
  );
}

/** Before there is a plan of steps: that the page is waiting, and for what. */
function Waiting({ text }: { text: string }) {
  return (
    <p className="flex items-center gap-3 text-[14px]">
      <Spinner size={18} label={text} />
      <span aria-hidden="true">{text}</span>
    </p>
  );
}

export function InstallWatchRoot() {
  const t = useT();
  const watch = useInstallWatch();
  const logo = logoFor();
  const { snapshot, elapsedSecs, connection } = watch;
  const steps = snapshot?.steps ?? [];
  const failed = snapshot?.status === InstallStatus.Failed;

  return (
    <main className="flex min-h-dvh items-center justify-center bg-ground px-4 py-8 text-ink">
      <Card className="w-full max-w-2xl">
        <CardHeader className="flex-row items-center gap-3">
          <img src={logo.url} alt="" title={t(logo.tip)} width={44} height={44} className="size-11 shrink-0 rounded-control object-cover" />
          <div className="min-w-0 flex-1">
            <Hint forward text={t("installWatch.subtitle")}>
              <CardTitle className="w-fit text-[17px]">{t(titleKey(snapshot))}</CardTitle>
            </Hint>
            {snapshot !== null && <Target snapshot={snapshot} />}
          </div>
          {snapshot !== null && (
            <Hint text={t("installWatch.elapsed")}>
              <p className="shrink-0 text-[17px] tabular-nums">{formatElapsed(elapsedSecs)}</p>
            </Hint>
          )}
        </CardHeader>
        <CardContent className="flex flex-col gap-5 pt-2">
          <Notices watch={watch} />
          {steps.length === 0 && !failed && connection !== ConnectionState.Reconnecting && (
            <Waiting text={snapshot?.activity ?? t("installWatch.waiting")} />
          )}
          <StepList steps={steps} measure={snapshot?.measure ?? null} sinceSnapshot={elapsedSecs - (snapshot?.elapsedSecs ?? 0)} failed={failed} />
          <Separator />
          <LogViewer logs={watch.logs} />
        </CardContent>
        <CardFooter className="justify-end gap-1.5">
          <LanguagePicker />
          <ThemeToggle />
        </CardFooter>
      </Card>
    </main>
  );
}
