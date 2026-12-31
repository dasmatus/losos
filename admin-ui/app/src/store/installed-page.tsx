import { PageHeader } from "@/components/page-header";
import { Empty, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import type { MessageKey } from "@/lib/i18n";
import type { Deployed } from "@/lib/deployed";
import { useT } from "@/lib/i18n-react";
import { RetryAlert } from "./catalogue-state";
import { RemoveButton } from "./catalogue-table";
import { DeployedCells, DeployedEdit, DeployedOpen, DeployedPin } from "./deployed-actions";
import { formatWhen } from "./sharing/shares";
import { useShop } from "./shop";
import type { StoreInstalled, StoreKind } from "./types";
import { useStoreActions } from "./use-store-actions";
import { useStoreDeployed } from "./use-store-deployed";

/* Everything that came from the Store: what it is, where it went, when. */

function kindKey(kind: StoreKind): MessageKey {
  switch (kind) {
    case "mcp":
      return "store.kind.mcp";
    case "service":
      return "store.kind.service";
    case "skill":
      return "store.kind.skill";
    case "template":
      return "store.kind.template";
    case "config":
      return "store.kind.config";
  }
}

export function InstalledPage() {
  const t = useT();
  const shop = useShop();
  const { rows } = useStoreDeployed();
  useStoreActions(null, null);
  return (
    <>
      <PageHeader title={t("store.view.installed")} />
      {shop.installedFailed || shop.installed === null ? (
        <RetryAlert variant="crit" text={t("store.failed")} onRetry={shop.reload} testId="store-failed" />
      ) : shop.installed.length === 0 ? (
        <Empty className="min-h-64" data-testid="store-empty">
          <EmptyHeader>
            <EmptyTitle>{t("store.noneInstalled")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      ) : (
        <Table data-testid="store-installed">
          <TableHeader>
            <TableRow className="hover:bg-transparent">
              <TableHead>{t("store.col.name")}</TableHead>
              <TableHead className="max-sm:hidden">{t("store.col.state")}</TableHead>
              <TableHead className="max-sm:hidden">{t("store.col.kind")}</TableHead>
              <TableHead className="max-md:hidden">{t("store.col.place")}</TableHead>
              <TableHead className="max-md:hidden">{t("store.col.added")}</TableHead>
              <TableHead>
                <span className="sr-only">{t("store.col.actions")}</span>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {shop.installed.map((record) => (
              <InstalledRow key={record.id} record={record} row={rows?.find((entry) => entry.id === record.id)} />
            ))}
          </TableBody>
        </Table>
      )}
    </>
  );
}

/** `row` is how it is doing, for a service. */
function InstalledRow({ record, row }: { record: StoreInstalled; row: Deployed | undefined }) {
  const t = useT();
  const shop = useShop();
  const assistant = shop.assistants.find((entry) => entry.slug === record.assistantSlug);
  const place =
    record.target === "assistant"
      ? (assistant?.display ?? record.assistantSlug ?? "")
      : record.kind === "template"
        ? "LosOS Cloud"
        : record.kind === "service"
          ? t("storeRunAs.runsAs", { account: record.runAs ?? "notshared" })
          : t("store.place.everyone");
  return (
    <TableRow data-testid="store-installed-item" data-item-id={record.itemId} data-kind={record.kind}>
      <DeployedCells name={record.name} row={row} />
      <TableCell className="max-sm:hidden">{t(kindKey(record.kind))}</TableCell>
      <TableCell className="max-md:hidden">{place}</TableCell>
      <TableCell className="max-md:hidden">{formatWhen(record.installedAt)}</TableCell>
      <TableCell className="py-1.5 text-right">
        <span className="inline-flex items-center gap-1.5">
          {row !== undefined && <DeployedOpen row={row} />}
          {row !== undefined && <DeployedEdit row={row} admin={shop.admin} disabled={shop.disabled} />}
          {row !== undefined && <DeployedPin row={row} />}
          <RemoveButton record={record} />
        </span>
      </TableCell>
    </TableRow>
  );
}
