import * as React from "react";
import { PageSection } from "@/components/page-header";
import { useWaitGame } from "@/components/play-while-waiting";
import { Table, TableBody, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import type { InstalledApp } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { RemoveAppDialog } from "@/screens/settings/remove-app-dialog";
import { useInstalledApps } from "@/screens/settings/use-installed-apps";
import { BoxAppRow } from "./box-app-row";
import { RetryAlert } from "./catalogue-state";

/** A box's apps with Remove, for the page a company edge has for the box
 *  (src/manage/). The box's own Store lists them in deployed-list.tsx. */
export function BoxApps({
  active,
  disabled,
}: {
  /** Whether to load anything yet: false while nobody is signed in. */
  active: boolean;
  disabled: boolean;
}) {
  const t = useT();
  const { state, refresh, remove } = useInstalledApps(active);
  const [removing, setRemoving] = React.useState<InstalledApp | null>(null);
  const records = state.kind === "ready" ? state.apps : [];
  // Fetching an app can take minutes: the wait offers a game.
  const waiting = useWaitGame(records.some((record) => record.phase === "installing"));
  if (records.length === 0 && state.kind !== "failed") return null;

  return (
    <PageSection title={t("install.installed")} hint={t("install.installedCaption")} action={waiting.offer} data-testid="box-apps">
      {state.kind === "failed" ? (
        <RetryAlert
          variant="crit"
          text={t("install.listFailed", { message: state.message })}
          onRetry={refresh}
          testId="box-apps-failed"
        />
      ) : (
        <Table>
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{t("store.col.name")}</TableHead>
              <TableHead>{t("store.col.state")}</TableHead>
              <TableHead className="max-md:hidden">{t("store.col.account")}</TableHead>
              <TableHead>
                <span className="sr-only">{t("store.col.actions")}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {records.map((record) => (
              <BoxAppRow
                key={record.release}
                record={record}
                disabled={disabled}
                onRemove={() => setRemoving(record)}
              />
            ))}
          </TableBody>
        </Table>
      )}
      {waiting.panel}
      <RemoveAppDialog record={removing} onClose={() => setRemoving(null)} onRemove={remove} />
    </PageSection>
  );
}
