import * as React from "react";
import { PageSection } from "@/components/page-header";
import { useWaitGame } from "@/components/play-while-waiting";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { refreshDeployed, type Deployed } from "@/lib/deployed";
import { useT } from "@/lib/i18n-react";
import { RemoveAppDialog } from "@/screens/settings/remove-app-dialog";
import { useRemoveApp } from "@/screens/settings/use-remove-app";
import { RetryAlert } from "./catalogue-state";
import { DeployedCells, DeployedEdit, DeployedOpen, DeployedPin } from "./deployed-actions";
import { RepairButton } from "./repairs/button";
import { useShop } from "./shop";
import { useStoreDeployed } from "./use-store-deployed";

/** The apps and the Store's services on the box: how each is doing now, its
 *  page, its pin and Remove. */
export function DeployedApps() {
  const t = useT();
  const shop = useShop();
  const { rows, failed } = useStoreDeployed();
  const remove = useRemoveApp(() => void refreshDeployed());
  const [removing, setRemoving] = React.useState<Deployed | null>(null);
  // Fetching an app can take minutes: the wait offers a game.
  const waiting = useWaitGame(rows?.some((row) => row.state === "preparing") === true);
  if ((rows ?? []).length === 0 && failed === null) return null;
  return (
    <PageSection title={t("deployed.title")} hint={t("deployed.hint")} action={waiting.offer} data-testid="box-apps">
      {rows === null || rows.length === 0 ? (
        <RetryAlert
          variant="crit"
          text={t("deployed.listFailed", { message: failed ?? "" })}
          onRetry={() => void refreshDeployed()}
          testId="box-apps-failed"
        />
      ) : (
        <Table>
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{t("store.col.name")}</TableHead>
              <TableHead className="max-sm:hidden">{t("store.col.state")}</TableHead>
              <TableHead className="max-md:hidden">{t("store.col.account")}</TableHead>
              <TableHead>
                <span className="sr-only">{t("store.col.actions")}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {rows.map((row) => (
              <DeployedRow key={row.key} row={row} onRemoveApp={() => setRemoving(row)} />
            ))}
          </TableBody>
        </Table>
      )}
      {waiting.panel}
      <RemoveAppDialog
        record={removing === null ? null : { release: removing.id, runAs: removing.runAs }}
        onClose={() => setRemoving(null)}
        onRemove={remove}
      />
    </PageSection>
  );
}

function DeployedRow({ row, onRemoveApp }: { row: Deployed; onRemoveApp: () => void }) {
  const shop = useShop();
  return (
    <TableRow data-testid="box-app" data-key={row.key}>
      <DeployedCells name={row.name} row={row} />
      <TableCell className="max-md:hidden">{row.runAs}</TableCell>
      <TableCell className="py-1.5 text-right">
        <span className="inline-flex items-center gap-1.5">
          <RepairButton row={row} />
          <DeployedOpen row={row} />
          <DeployedEdit row={row} admin={shop.admin} disabled={shop.disabled} />
          <DeployedPin row={row} />
          <RemoveDeployed row={row} onRemoveApp={onRemoveApp} />
        </span>
      </TableCell>
    </TableRow>
  );
}

/** An app asks first. A service is the whole box's, so only an
 *  administrator takes it off, as on its own page of the Store. */
function RemoveDeployed({ row, onRemoveApp }: { row: Deployed; onRemoveApp: () => void }) {
  const t = useT();
  const shop = useShop();
  const record = shop.installed?.find((entry) => entry.id === row.id);
  if (row.kind === "service" && (!shop.admin || record === undefined)) return null;
  const busy = row.state === "removing" || (row.kind === "app" ? row.state === "preparing" : shop.removing !== null);
  return (
    <Button
      size="sm"
      variant="ghost"
      disabled={shop.disabled || busy}
      onClick={() => (record === undefined ? onRemoveApp() : void shop.remove(record))}
      aria-label={t("deployed.removeLabel", { name: row.name })}
    >
      {t(shop.removing === row.id ? "store.removing" : "install.remove")}
    </Button>
  );
}
