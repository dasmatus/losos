import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
} from "@/components/ui/code-block";
import { Spinner } from "@/components/ui/progress";
import { toast } from "@/components/ui/toast";
import { inLososApp } from "@/lib/desktop-app";
import { useT } from "@/lib/i18n-react";
import { cloud, isAbort, type Device } from "./api";
import { ConfirmDialog, explain, failed } from "./dialogs";
import { formatFull, formatWhen } from "./format";
import { bump, useRevision } from "./store";
import { Laptop, Smartphone } from "@keyline-icons/react";
import { GetApp } from "@/components/get-app";
import { Hint } from "@/components/hint";
import { SetUpHere } from "@/components/set-up-here";
import { ViewHeader } from "./view-header";

function phoneLike(name: string): boolean {
  return /android|iphone|ipad|ios|mobile/i.test(name);
}

function Address({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex flex-col gap-1">
      <span className="text-[12.5px] text-muted">{label}</span>
      <CodeBlock size="sm" className="w-full">
        <CodeBlockHeader>
          <CodeBlockActions>
            <CodeBlockCopyButton value={value} className="size-5 [&_svg]:size-3.5" />
          </CodeBlockActions>
        </CodeBlockHeader>
        <CodeBlockContent wrap data-private="">{value}</CodeBlockContent>
      </CodeBlock>
    </div>
  );
}

/** The computers and phones that sync, and how to add one. */
export function DevicesView() {
  const t = useT();
  const revision = useRevision();
  const [devices, setDevices] = React.useState<Device[] | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const [revoking, setRevoking] = React.useState<Device | null>(null);
  const origin = window.location.origin;

  React.useEffect(() => {
    const ctl = new AbortController();
    cloud.devices(ctl.signal).then(
      (r) => setDevices([...r.devices].sort((a, b) => b.lastUsed - a.lastUsed || b.created - a.created)),
      (err: unknown) => {
        if (!isAbort(err)) setError(explain(err));
      },
    );
    return () => ctl.abort();
  }, [revision]);

  return (
    <div className="flex flex-col gap-4">
      <ViewHeader title={t("cloud.nav.devices")} summary={t("cloud.view.devices")} />

      <section className="flex flex-col gap-3" aria-labelledby="cloud-connect-title">
        <div className="flex">
          <Hint text={t("cloud.devices.addBody")}>
            <h2 id="cloud-connect-title" className="text-sm font-semibold">
              {t("cloud.devices.addTitle")}
            </h2>
          </Hint>
        </div>
        <Address label={t("cloud.devices.server")} value={origin} />
        <Address label={t("cloud.devices.webdav")} value={`${origin}/remote.php/webdav/`} />
        <SetUpHere />
      </section>

      {!inLososApp() && (
        <section className="mt-2 flex flex-col gap-3" aria-labelledby="cloud-get-app-title">
          <h2 id="cloud-get-app-title" className="text-sm font-semibold">
            {t("getApp.title")}
          </h2>
          <GetApp />
        </section>
      )}

      <section className="mt-2 flex flex-col gap-3" aria-labelledby="cloud-devices-title">
        <h2 id="cloud-devices-title" className="text-sm font-semibold">
          {t("cloud.devices.listTitle")}
        </h2>
        {error !== null ? (
          <Alert variant="crit">
            <AlertDescription>{error}</AlertDescription>
          </Alert>
        ) : devices === null ? (
          <Spinner />
        ) : devices.length === 0 ? (
          <p className="rounded-card border border-dashed border-line p-6 text-center text-[13px] text-muted">{t("cloud.devices.none")}</p>
        ) : (
          <Table data-devices>
            <TableHeader>
              <TableRow className="hover:bg-transparent">
                <TableHead>{t("cloud.col.name")}</TableHead>
                <TableHead className="max-sm:hidden">{t("cloud.col.synced")}</TableHead>
                <TableHead className="w-0">
                  <span className="sr-only">{t("cloud.trash.actions")}</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {devices.map((d) => (
                <TableRow key={d.id}>
                  <TableCell className="w-full max-w-0">
                    <span className="flex min-w-0 items-center gap-3">
                      <KeylineIcon
                        icon={phoneLike(d.name) ? Smartphone : Laptop}
                        size={22}
                        strokeWidth={1.5}
                        color="currentColor"
                        className="shrink-0 text-muted"
                        aria-hidden="true"
                      />
                      <span className="truncate font-medium">{d.name}</span>
                    </span>
                  </TableCell>
                  <TableCell className="text-muted max-sm:hidden" title={formatFull(d.created)}>
                    {d.lastUsed > 0 ? formatWhen(d.lastUsed) : t("cloud.devices.added", { when: formatWhen(d.created) })}
                  </TableCell>
                  <TableCell>
                    <Button size="sm" variant="secondary" onClick={() => setRevoking(d)}>
                      {t("cloud.devices.revoke")}
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </section>

      <ConfirmDialog
        open={revoking !== null}
        onOpenChange={(o) => !o && setRevoking(null)}
        title={t("cloud.devices.revokeTitle", { name: revoking?.name ?? "" })}
        body={t("cloud.devices.revokeBody")}
        confirm={t("cloud.devices.revoke")}
        onConfirm={() => {
          const d = revoking;
          if (d === null) return;
          cloud.revokeDevice(d.id).then(
            () => {
              toast.done(t("cloud.devices.revoked", { name: d.name }), undefined, { keep: true });
              bump();
            },
            (err: unknown) => failed(t("cloud.devices.revokeFailed"), err),
          );
        }}
      />
    </div>
  );
}
