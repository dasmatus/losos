import * as React from "react";
import { toast } from "@/components/ui/toast";
import type { AppRunAs } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { installStoreItem } from "./api";
import { AssistantInstallDialog } from "./assistant-install-dialog";
import { ServiceInstallDialog } from "./service-install-dialog";
import { useShop } from "./shop";
import type { StoreInstallRequest, StoreItem } from "./types";

/* Installing from any page of the Store. A thing with nothing to choose (a
 * template, or a skill on a box with one assistant) installs at once; an
 * add-on, or a skill with several assistants, asks where it goes; a service
 * asks for its name and account. */

export interface Installer {
  /** The item being installed right now. */
  busy: string | null;
  open: (item: StoreItem) => void;
  /** The dialogs, for the page to draw once. */
  dialogs: React.ReactNode;
}

export function useInstaller(runAs: readonly AppRunAs[] = ["notshared"]): Installer {
  const t = useT();
  const shop = useShop();
  const [busy, setBusy] = React.useState<string | null>(null);
  const [asking, setAsking] = React.useState<StoreItem | null>(null);

  /** Whether it worked; a refusal is said in a toast. */
  const send = async (item: StoreItem, request: StoreInstallRequest): Promise<boolean> => {
    setBusy(item.id);
    try {
      const record = await installStoreItem(request);
      toast.success(
        item.kind === "template"
          ? t(record.keptExisting === true ? "storeTemplates.kept" : "storeTemplates.added", { name: item.name })
          : t("store.installedToast", { name: item.name }),
      );
      await shop.reload();
      return true;
    } catch (error) {
      toast.error(t("store.installFailed", { name: item.name }), error instanceof Error ? error.message : undefined, {
        help: "apps",
      });
      return false;
    } finally {
      setBusy(null);
    }
  };

  const open = (item: StoreItem): void => {
    const [only, ...others] = shop.assistants;
    if (item.kind === "template") {
      void send(item, { itemId: item.id, target: "box" });
    } else if (item.kind === "skill" && only !== undefined && others.length === 0) {
      void send(item, { itemId: item.id, target: "assistant", assistantSlug: only.slug });
    } else {
      setAsking(item);
    }
  };

  const dialog = { sending: busy !== null, onClose: () => setAsking(null), onInstall: send };
  const service = asking?.kind === "service";
  return {
    busy,
    open,
    dialogs: (
      <>
        <AssistantInstallDialog item={service ? null : asking} {...dialog} />
        <ServiceInstallDialog item={service ? asking : null} runAs={runAs} {...dialog} />
      </>
    ),
  };
}
