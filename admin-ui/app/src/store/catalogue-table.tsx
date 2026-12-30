import * as React from "react";
import { Explained } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { CircleCheck } from "@keyline-icons/react";
import { useShop } from "./shop";
import type { ServiceGroup } from "./service-groups";
import type { StoreInstalled, StoreItem } from "./types";
import type { Installer } from "./use-installer";

/* The one table every catalogue of the Store is drawn with: what a thing is
 * called, who it comes from, and Install or Remove. */

export interface CatalogueTableProps {
  items: readonly StoreItem[];
  /** The same items under a heading each; without it they are one list. */
  groups?: readonly ServiceGroup[];
  /** The third column: who published it, or the repository it is in. */
  from: "publisher" | "source";
  fromLabel: string;
  installer: Installer;
  /** Nothing of this kind can be added right now; the page says why. */
  blocked?: boolean;
  /** Instead of Remove, for a thing that is opened once it is there. */
  installedAction?: (item: StoreItem, record: StoreInstalled) => React.ReactNode;
}

export function CatalogueTable({ items, groups, from, fromLabel, installer, blocked = false, installedAction }: CatalogueTableProps) {
  const t = useT();
  const row = (item: StoreItem) => (
    <TableRow key={item.id} data-testid="store-item" data-item-id={item.id} data-kind={item.kind}>
      <TableCell className="w-full max-w-0">
        <ItemName item={item} />
      </TableCell>
      <TableCell className="max-w-52 max-sm:hidden">
        <span className="flex min-w-0 items-center gap-1.5">
          <span className="truncate">{item[from]}</span>
          {item.verified === true && <Verified />}
        </span>
      </TableCell>
      <TableCell className="py-1.5 text-right">
        <ItemAction item={item} installer={installer} blocked={blocked} installedAction={installedAction} />
      </TableCell>
    </TableRow>
  );
  return (
    <Table data-testid="store-catalogue">
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead>{t("store.col.name")}</TableHead>
          <TableHead className="max-sm:hidden">{fromLabel}</TableHead>
          <TableHead>
            <span className="sr-only">{t("store.col.actions")}</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {groups === undefined
          ? items.map(row)
          : groups.map((group) => (
              <React.Fragment key={group.id}>
                <GroupHeading label={t(group.labelKey)} id={group.id} />
                {group.items.map(row)}
              </React.Fragment>
            ))}
      </TableBody>
    </Table>
  );
}

function GroupHeading({ label, id }: { label: string; id: string }) {
  return (
    <TableRow className="hover:bg-transparent" data-testid="store-group" data-group={id}>
      <th colSpan={3} scope="colgroup" className="px-3.5 pt-7 pb-2 text-left text-[15px] font-semibold text-ink">
        {label}
      </th>
    </TableRow>
  );
}

/** The name, whose tooltip says what the thing does. */
function ItemName({ item }: { item: StoreItem }) {
  return (
    <Explained text={item.summary}>
      <span className="block w-fit max-w-full truncate font-medium text-ink">{item.name}</span>
    </Explained>
  );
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
