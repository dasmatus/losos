import { PageHeader } from "@/components/page-header";
import { Empty, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { RetryAlert } from "./catalogue-state";
import { RemoveButton, TableSkeleton } from "./catalogue-table";
import { formatWhen } from "./sharing/shares";
import { useShop } from "./shop";
import type { StoreInstalled, StoreKind } from "./types";
import { useStoreActions } from "./use-store-actions";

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
  useStoreActions(null, null);
  return (
    <>
      <PageHeader title={t("store.view.installed")} />
      {shop.installedFailed ? (
        <RetryAlert variant="crit" text={t("store.failed")} onRetry={() => void shop.reload()} testId="store-failed" />
      ) : shop.installed === null ? (
        <TableSkeleton />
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
              <InstalledRow key={record.id} record={record} />
            ))}
          </TableBody>
        </Table>
      )}
    </>
  );
}

function InstalledRow({ record }: { record: StoreInstalled }) {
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
      <TableCell className="w-full max-w-56 truncate font-medium">{record.name}</TableCell>
      <TableCell className="text-muted max-sm:hidden">{t(kindKey(record.kind))}</TableCell>
      <TableCell className="text-muted max-md:hidden">{place}</TableCell>
      <TableCell className="text-muted max-md:hidden">{formatWhen(record.installedAt)}</TableCell>
      <TableCell className="py-1.5 text-right">
        <RemoveButton record={record} />
      </TableCell>
    </TableRow>
  );
}
