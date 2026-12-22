/* The browser install progress page: the box's steps, progress, notices
 * and live log, centred on one card with no shell or header. */

import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import type { MessageKey } from "@/lib/i18n";
import { logoFor } from "@/lib/logo";
import { Hint } from "@/components/hint";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from "@/components/ui/card";
import { LanguagePicker } from "@/components/ui/language-picker";
import { Progress } from "@/components/ui/progress";
import { Separator } from "@/components/ui/separator";
import { ThemeToggle } from "@/components/ui/theme-toggle";
import { Alert as AlertIcon, CircleCheck, Clock, HardDrive, Info, RefreshCcw } from "@keyline-icons/react";
import { LogViewer } from "./log-viewer";
import { StepList } from "./step-list";
import { useInstallWatch } from "./use-install-watch";
import { ConnectionState, InstallStatus } from "./types";

function formatElapsed(total: number): string {
  const secs = Math.max(0, Math.floor(total));
  const hours = Math.floor(secs / 3600);
  const minutes = Math.floor((secs % 3600) / 60);
  const seconds = secs % 60;
  const pad = (value: number): string => String(value).padStart(2, "0");
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(seconds)}` : `${minutes}:${pad(seconds)}`;
}

function statusKey(status: InstallStatus): MessageKey {
  if (status === InstallStatus.Succeeded) return "installWatch.status.installed";
  if (status === InstallStatus.Failed) return "installWatch.status.failed";
  return "installWatch.status.installing";
}

function connectionKey(state: ConnectionState): MessageKey {
  if (state === ConnectionState.Live) return "installWatch.connection.live";
  if (state === ConnectionState.Reconnecting) return "installWatch.connection.reconnecting";
  if (state === ConnectionState.Rebooting) return "installWatch.connection.rebooting";
  return "installWatch.connection.connecting";
}

function statusVariant(status: InstallStatus): "warn" | "ok" | "crit" {
  if (status === InstallStatus.Succeeded) return "ok";
  return status === InstallStatus.Failed ? "crit" : "warn";
}

function connectionVariant(state: ConnectionState): "neutral" | "ok" | "warn" | "local" {
  if (state === ConnectionState.Live) return "ok";
  if (state === ConnectionState.Connecting) return "neutral";
  return state === ConnectionState.Rebooting ? "local" : "warn";
}

/** The neutral badge writes in grey; this page has no grey text. */
function connectionInk(state: ConnectionState): string | undefined {
  return state === ConnectionState.Connecting ? "text-ink" : undefined;
}

function AlertGlyph({ icon }: { icon: IconComponent }) {
  return <KeylineIcon icon={icon} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />;
}

export function InstallWatchRoot() {
  const t = useT();
  const watch = useInstallWatch();
  const logo = logoFor();
  const snapshot = watch.snapshot;
  const status = snapshot?.status ?? null;
  const running = status === InstallStatus.Running;
  const succeeded = status === InstallStatus.Succeeded;
  const failed = status === InstallStatus.Failed;
  const percent = snapshot?.progressPercent ?? 0;
  const drives = snapshot?.drives ?? [];
  const activity = snapshot?.activity ?? (running ? t("installWatch.progress.working") : "");
  const networkWait = snapshot?.networkWaitSecs ?? null;
  const rebooting = succeeded && snapshot?.rebooting === true;

  return (
    <main className="flex min-h-dvh items-center justify-center bg-ground px-4 py-8 text-ink">
      <Card className="w-full max-w-2xl">
        <CardHeader>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="flex min-w-0 items-center gap-3">
              <img src={logo.url} alt="" title={t(logo.tip)} width={44} height={44} className="size-11 shrink-0 rounded-control object-cover" />
              <div className="min-w-0">
                <Hint forward text={t("installWatch.subtitle")}>
                  <CardTitle className="text-[17px]">{t("installWatch.title")}</CardTitle>
                </Hint>
              </div>
            </div>
            <div className="flex shrink-0 flex-wrap items-center gap-1.5">
              {status !== null && <Badge variant={statusVariant(status)}>{t(statusKey(status))}</Badge>}
              <Badge variant={connectionVariant(watch.connection)} className={connectionInk(watch.connection)}>{t(connectionKey(watch.connection))}</Badge>
            </div>
          </div>
        </CardHeader>
        <CardContent className="flex flex-col gap-4">
          <dl className="grid gap-3 rounded-control bg-sunk px-3.5 py-3 text-[12.5px] sm:grid-cols-2">
            <div className="flex items-start gap-2.5">
              <KeylineIcon icon={HardDrive} size={18} strokeWidth={1.5} color="currentColor" className="mt-0.5 shrink-0 text-muted" aria-hidden="true" />
              <div className="min-w-0">
                <dt className="font-medium text-ink">{t("installWatch.host")}</dt>
                <dd className="numeric break-all">
                  {snapshot === null ? t("installWatch.waiting") : snapshot.hostName}
                </dd>
                <dt className="mt-1.5 font-medium text-ink">{t("installWatch.target")}</dt>
                <dd className="numeric break-all">
                  {drives.length > 0 ? drives.join(", ") : t("installWatch.waiting")}
                </dd>
              </div>
            </div>
            <div className="flex items-start gap-2.5">
              <KeylineIcon icon={Clock} size={18} strokeWidth={1.5} color="currentColor" className="mt-0.5 shrink-0 text-muted" aria-hidden="true" />
              <div>
                <dt className="font-medium text-ink">{t("installWatch.elapsed")}</dt>
                <dd className="numeric">{formatElapsed(watch.elapsedSecs)}</dd>
              </div>
            </div>
          </dl>

          {networkWait !== null && (
            <Alert variant="warn">
              <AlertGlyph icon={Info} />
              <AlertTitle>{t("installWatch.notice.networkWait", { secs: networkWait })}</AlertTitle>
            </Alert>
          )}
          {snapshot !== null && !snapshot.tpm && (
            <Alert variant="warn">
              <AlertGlyph icon={AlertIcon} />
              <AlertDescription><p>{t("installWatch.notice.noTpm")}</p></AlertDescription>
            </Alert>
          )}
          {watch.connection === ConnectionState.Reconnecting && !failed && (
            <Alert variant="warn">
              <AlertGlyph icon={RefreshCcw} />
              <AlertDescription>
                <p>{t("installWatch.notice.reconnecting")}</p>
                <p><Button size="sm" variant="secondary" onClick={watch.retry}>{t("installWatch.retry")}</Button></p>
              </AlertDescription>
            </Alert>
          )}
          {succeeded && snapshot !== null && (
            <Alert variant="ok">
              <AlertGlyph icon={CircleCheck} />
              <AlertDescription>
                <p>{rebooting ? t("installWatch.notice.rebooting", { host: snapshot.hostName }) : t("installWatch.notice.installed")}</p>
              </AlertDescription>
            </Alert>
          )}
          {failed && snapshot !== null && (
            <Alert variant="crit">
              <AlertGlyph icon={AlertIcon} />
              <AlertTitle>{t("installWatch.notice.failed")}</AlertTitle>
              <AlertDescription>
                <p>{snapshot.error ?? t("installWatch.error.unknown")}</p>
                <p><Button size="sm" variant="secondary" onClick={watch.retry}>{t("installWatch.retry")}</Button></p>
              </AlertDescription>
            </Alert>
          )}

          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between gap-2 text-[12.5px]">
              <span>{t("installWatch.progress")}</span>
              <span className="numeric">{percent}%</span>
            </div>
            <Progress value={percent} label={t("installWatch.progress")} />
            {activity !== "" && <p className="text-[12.5px]">{activity}</p>}
          </div>

          <Separator />
          <StepList steps={snapshot?.steps ?? []} />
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
