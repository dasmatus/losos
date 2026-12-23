import type * as React from "react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Alert as AlertIcon, CircleCheck, Info, RefreshCcw } from "@keyline-icons/react";
import type { InstallWatch } from "./use-install-watch";
import { ConnectionState, InstallStatus } from "./types";

function Notice({ tone, icon, children }: { tone: "ok" | "warn" | "crit"; icon: IconComponent; children: React.ReactNode }) {
  return (
    <Alert variant={tone}>
      <KeylineIcon icon={icon} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertDescription>{children}</AlertDescription>
    </Alert>
  );
}

/** What the person watching has to know or do, and nothing else. */
export function Notices({ watch }: { watch: InstallWatch }) {
  const t = useT();
  const { snapshot, connection, retry } = watch;
  const failed = snapshot?.status === InstallStatus.Failed;
  const again = (
    <p>
      <Button size="sm" variant="secondary" onClick={retry}>
        {t("installWatch.retry")}
      </Button>
    </p>
  );
  return (
    <>
      {snapshot !== null && failed && (
        <Notice tone="crit" icon={AlertIcon}>
          <p className="break-words">{snapshot.error ?? t("installWatch.error.unknown")}</p>
          {again}
        </Notice>
      )}
      {connection === ConnectionState.Reconnecting && !failed && (
        <Notice tone="warn" icon={RefreshCcw}>
          <p>{t("installWatch.notice.reconnecting")}</p>
          {again}
        </Notice>
      )}
      {snapshot?.status === InstallStatus.Succeeded && (
        <Notice tone="ok" icon={CircleCheck}>
          <p>{snapshot.rebooting ? t("installWatch.notice.rebooting", { host: snapshot.hostName }) : t("installWatch.notice.installed")}</p>
        </Notice>
      )}
      {typeof snapshot?.networkWaitSecs === "number" && (
        <Notice tone="warn" icon={Info}>
          <p>{t("installWatch.notice.networkWait", { secs: snapshot.networkWaitSecs })}</p>
        </Notice>
      )}
      {snapshot !== null && snapshot.steps.length > 0 && !snapshot.tpm && (
        <Notice tone="warn" icon={AlertIcon}>
          <p>{t("installWatch.notice.noTpm")}</p>
        </Notice>
      )}
    </>
  );
}
