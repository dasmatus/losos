import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { repairStart } from "@/graph/box/repairs";
import type { Deployed } from "@/lib/deployed";
import { getLocale } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { usePartRead } from "@/screens/settings/box-read";
import { messageOf } from "../sharing/shares";
import { useShop } from "../shop";
import { repairsRead } from "./read";

/** Repair, on an app or a service that does not work. Only administrators
 *  have it, and only while repairs are on. */
export function RepairButton({ row }: { row: Deployed }) {
  const t = useT();
  const shop = useShop();
  const { state: repairs, put } = usePartRead(repairsRead);
  const [asking, setAsking] = React.useState(false);
  if (!shop.admin || repairs === null) return null;
  const { running } = repairs;
  const mine = running !== null && running.kind === row.kind && running.id === row.id;
  if (!mine && row.state !== "failed") return null;

  const repair = async (): Promise<void> => {
    setAsking(true);
    try {
      put(await repairStart({ input: { kind: row.kind, id: row.id, lang: getLocale() } }));
    } catch (error) {
      toast.error(messageOf(error));
    } finally {
      setAsking(false);
    }
  };

  const button = (
    <Button
      size="sm"
      variant="outline"
      disabled={shop.disabled || asking || running !== null}
      onClick={() => void repair()}
      aria-label={mine ? undefined : t("repairs.repairLabel", { name: row.name })}
    >
      {t(mine ? "repairs.repairing" : "repairs.repair")}
    </Button>
  );
  return running !== null && !mine ? <Hint text={t("repairs.busy")}><span>{button}</span></Hint> : button;
}
