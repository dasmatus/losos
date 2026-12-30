import * as React from "react";
import { toast } from "@/components/ui/toast";
import { useMe } from "@/lib/api";
import { refreshDeployed } from "@/lib/deployed";
import { useT } from "@/lib/i18n-react";
import { listStoreInstalled, removeStoreInstalled } from "./api";
import { loadAssistants, type AssistantOption } from "./assistants";
import type { StoreInstalled, StoreItem } from "./types";

/* What every page of the Store shares: what is installed, the assistants
 * things can go to, and who is asking. */

export interface Shop {
  /** Signed in, so there is something to load. */
  active: boolean;
  /** Nothing may be changed right now: signed out, or a rebuild runs. */
  disabled: boolean;
  admin: boolean;
  /** Null until the box has answered. */
  installed: readonly StoreInstalled[] | null;
  installedFailed: boolean;
  assistants: readonly AssistantOption[];
  recordsOf: (item: StoreItem) => StoreInstalled[];
  reload: () => Promise<void>;
  /** The record being removed. */
  removing: string | null;
  remove: (record: StoreInstalled) => Promise<void>;
}

const ShopContext = React.createContext<Shop | null>(null);

export function useShop(): Shop {
  const shop = React.useContext(ShopContext);
  if (shop === null) throw new Error("useShop outside the Store");
  return shop;
}

export function ShopProvider({
  active,
  disabled,
  children,
}: {
  active: boolean;
  disabled: boolean;
  children: React.ReactNode;
}) {
  const t = useT();
  const admin = useMe()?.admin === true;
  const [installed, setInstalled] = React.useState<readonly StoreInstalled[] | null>(null);
  const [installedFailed, setInstalledFailed] = React.useState(false);
  const [assistants, setAssistants] = React.useState<readonly AssistantOption[]>([]);
  const [removing, setRemoving] = React.useState<string | null>(null);

  const reload = React.useCallback(async (): Promise<void> => {
    void refreshDeployed();
    try {
      const list = await listStoreInstalled();
      setInstalled(Array.isArray(list.items) ? list.items : []);
      setInstalledFailed(false);
    } catch {
      setInstalledFailed(true);
    }
  }, []);

  React.useEffect(() => {
    if (!active) return;
    void reload();
    void loadAssistants().then(setAssistants);
  }, [active, reload]);

  const remove = async (record: StoreInstalled): Promise<void> => {
    setRemoving(record.id);
    try {
      await removeStoreInstalled(record.id);
      toast.success(t("store.removed", { name: record.name }));
      await reload();
    } catch (error) {
      toast.error(t("store.removeFailed", { name: record.name }), error instanceof Error ? error.message : undefined, {
        help: "apps",
      });
    } finally {
      setRemoving(null);
    }
  };

  const shop: Shop = {
    active,
    disabled,
    admin,
    installed,
    installedFailed,
    assistants,
    recordsOf: (item) => (installed ?? []).filter((record) => record.itemId === item.id),
    reload,
    removing,
    remove,
  };
  return <ShopContext.Provider value={shop}>{children}</ShopContext.Provider>;
}
