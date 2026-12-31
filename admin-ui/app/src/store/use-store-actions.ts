import { useT } from "@/lib/i18n-react";
import { useAppActions, type AppAction } from "@/palette/app-actions";
import { Download } from "@keyline-icons/react";
import { useShop } from "./shop";
import type { StoreItem } from "./types";
import type { Installer } from "./use-installer";

/* The Store has no search box of its own: what is on the open page is found
 * and installed from the search every page has (src/palette/). Each page
 * calls this once, with its rows and its own buttons. */
export function useStoreActions(
  items: readonly StoreItem[] | null,
  installer: Installer | null,
  own: readonly AppAction[] = [],
): void {
  const t = useT();
  const shop = useShop();
  const rows: AppAction[] = (items ?? []).map((item) => ({
    id: `store-${item.id}`,
    title: t("store.installLabel", { name: item.name }),
    icon: Download,
    words: [item.summary, item.publisher, item.author ?? "", item.source, item.category ?? ""].join(" "),
    whenTyped: true,
    hidden: installer === null || shop.disabled || shop.recordsOf(item).length > 0,
    run: () => installer?.open(item),
  }));
  useAppActions(t("shell.nav.apps"), [...own, ...rows]);
}
