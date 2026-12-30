import * as React from "react";
import { toast } from "@/components/ui/toast";
import { askAgain } from "@/kept/use-kept";
import { getMe, useMe } from "@/lib/api";
import { refreshDeployed } from "@/lib/deployed";
import { useT } from "@/lib/i18n-react";
import { remembered } from "@/offline/remembered";
import { pageRead, partRead, usePageRead, usePartRead } from "@/screens/settings/box-read";
import { listStoreInstalled, removeStoreInstalled } from "./api";
import { loadAssistants, type AssistantOption } from "./assistants";
import type { StoreInstalled, StoreItem } from "./types";

/* What every page of the Store shares: what is installed, the assistants
 * things can go to, and who is asking. */

export interface Shop {
  /** Nothing may be changed right now: signed out, or a rebuild runs. */
  disabled: boolean;
  admin: boolean;
  /** Null when the box never answered. */
  installed: readonly StoreInstalled[] | null;
  installedFailed: boolean;
  assistants: readonly AssistantOption[];
  recordsOf: (item: StoreItem) => StoreInstalled[];
  reload: () => void;
  /** The record being removed. */
  removing: string | null;
  remove: (record: StoreInstalled) => Promise<void>;
}

interface Installed {
  installed: readonly StoreInstalled[] | null;
  installedFailed: boolean;
}

export const installedRead = pageRead<Installed>("store installed", {
  ask: async () => {
    const { items } = await listStoreInstalled();
    return { installed: Array.isArray(items) ? items : [], installedFailed: false };
  },
  refused: (_error, last) => ({ installed: last?.installed ?? null, installedFailed: true }),
});

export const assistantsRead = partRead<readonly AssistantOption[]>("store assistants", {
  ask: loadAssistants,
  refused: (_error, last) => last ?? [],
});

/** Until the box has said who is here, whoever was here last. */
export function storeAdmin(): boolean {
  return (getMe() ?? remembered())?.admin === true;
}

function useStoreAdmin(): boolean {
  useMe();
  return storeAdmin();
}

const ShopContext = React.createContext<Shop | null>(null);

export function useShop(): Shop {
  const shop = React.useContext(ShopContext);
  if (shop === null) throw new Error("useShop outside the Store");
  return shop;
}

export function ShopProvider({
  disabled,
  children,
}: {
  disabled: boolean;
  children: React.ReactNode;
}) {
  const t = useT();
  const admin = useStoreAdmin();
  const { state: { installed, installedFailed }, refresh } = usePageRead(installedRead);
  const { state: assistants } = usePartRead(assistantsRead);
  const [removing, setRemoving] = React.useState<string | null>(null);

  // What is installed changed, so how it is doing did too.
  const reload = (): void => {
    void refreshDeployed();
    refresh();
  };

  const remove = async (record: StoreInstalled): Promise<void> => {
    setRemoving(record.id);
    try {
      await removeStoreInstalled(record.id);
      toast.success(t("store.removed", { name: record.name }));
      void refreshDeployed();
      await askAgain(installedRead.key);
    } catch (error) {
      toast.error(t("store.removeFailed", { name: record.name }), error instanceof Error ? error.message : undefined, {
        help: "apps",
      });
    } finally {
      setRemoving(null);
    }
  };

  const shop: Shop = {
    disabled,
    admin,
    installed,
    installedFailed,
    assistants: assistants ?? [],
    recordsOf: (item) => (installed ?? []).filter((record) => record.itemId === item.id),
    reload,
    removing,
    remove,
  };
  return <ShopContext.Provider value={shop}>{children}</ShopContext.Provider>;
}
