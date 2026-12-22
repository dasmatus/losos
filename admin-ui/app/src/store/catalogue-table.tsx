import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { CircleCheck } from "@keyline-icons/react";
import { useShop } from "./shop";
import type { StoreInstalled, StoreItem } from "./types";
import type { Installer } from "./use-installer";

/* The one table every catalogue of the Store is drawn with: what a thing is
 * called, what it does, who it comes from, and Install or Remove. */

export interface CatalogueTableProps {
  items: readonly StoreItem[];
  /** The third column: who published it, or the repository it is in. */
  from: "publisher" | "source";
  fromLabel: string;
  installer: Installer;
  /** Nothing of this kind can be added right now; the page says why. */
  blocked?: boolean;
  /** Instead of Remove, for a thing that is opened once it is there. */
  installedAction?: (item: StoreItem, record: StoreInstalled) => React.ReactNode;
}

export function CatalogueTable({ items, from, fromLabel, installer, blocked = false, installedAction }: CatalogueTableProps) {
  const t = useT();
  return (
    <Table data-testid="store-catalogue">
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead>{t("store.col.name")}</TableHead>
          <TableHead className="max-md:hidden">{t("store.col.description")}</TableHead>
          <TableHead className="max-sm:hidden">{fromLabel}</TableHead>
          <TableHead>
            <span className="sr-only">{t("store.col.actions")}</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {items.map((item) => (
          <TableRow key={item.id} data-testid="store-item" data-item-id={item.id} data-kind={item.kind}>
            <TableCell className="max-w-56 text-muted max-md:w-full max-md:max-w-0">
              <ItemName item={item} />
              <span className="block truncate md:hidden">{item.summary}</span>
            </TableCell>
            <TableCell className="w-full max-w-80 truncate text-muted max-md:hidden">{item.summary}</TableCell>
            <TableCell className="max-w-52 text-muted max-sm:hidden">
              <span className="flex min-w-0 items-center gap-1.5">
                <span className="truncate">{item[from]}</span>
                {item.verified === true && <Verified />}
              </span>
            </TableCell>
            <TableCell className="py-1.5 text-right">
              <ItemAction item={item} installer={installer} blocked={blocked} installedAction={installedAction} />
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}

/** The name, which says what the thing does where its column does not fit. */
function ItemName({ item }: { item: StoreItem }) {
  const name = <span className="block truncate font-medium text-ink">{item.name}</span>;
  return item.summary === "" ? name : <Hint text={item.summary}>{name}</Hint>;
}

function Verified() {
  const t = useT();
  return (
    <KeylineIcon
      icon={CircleCheck}
      size={14}
      strokeWidth={1.5}
      color="currentColor"
      className="shrink-0 text-ok"
      role="img"
      aria-label={t("store.verified")}
    />
  );
}

function ItemAction({
  item,
  installer,
  blocked,
  installedAction,
}: Pick<CatalogueTableProps, "installer" | "blocked" | "installedAction"> & { item: StoreItem }) {
  const t = useT();
  const shop = useShop();
  const records = shop.recordsOf(item);
  const [record] = records;
  const installing = installer.busy === item.id;
  // An add-on or a skill can go to one more assistant; anything else is
  // there once.
  const places = item.kind === "skill" || item.kind === "mcp" ? shop.assistants.length : 1;
  return (
    <span className="inline-flex items-center gap-1.5">
      {record !== undefined && installedAction?.(item, record)}
      {record !== undefined && installedAction === undefined && records.length === 1 && <RemoveButton record={record} />}
      {(records.length === 0 || records.length < places) && (
        <Button
          size="sm"
          variant="secondary"
          disabled={shop.disabled || blocked || installer.busy !== null || shop.installed === null}
          onClick={() => installer.open(item)}
          aria-label={t("store.installLabel", { name: item.name })}
          data-testid="store-install"
        >
          {t(installing ? "store.installing" : "store.install")}
        </Button>
      )}
    </span>
  );
}

export function RemoveButton({ record }: { record: StoreInstalled }) {
  const t = useT();
  const shop = useShop();
  if (record.kind === "service" && !shop.admin) return null;
  return (
    <Button
      size="sm"
      variant="ghost"
      disabled={shop.disabled || shop.removing !== null}
      onClick={() => void shop.remove(record)}
      aria-label={t("store.removeLabel", { name: record.name })}
      data-testid="store-remove"
    >
      {t(shop.removing === record.id ? "store.removing" : "store.remove")}
    </Button>
  );
}

/** The rows to come, while there is nothing to show yet. */
export function TableSkeleton({ rows = 6 }: { rows?: number }) {
  const t = useT();
  return (
    <div className="flex flex-col gap-2" role="status" aria-label={t("store.loading")} data-testid="store-loading">
      {Array.from({ length: rows }, (_, row) => (
        <Skeleton key={row} className="h-10 w-full" />
      ))}
    </div>
  );
}
