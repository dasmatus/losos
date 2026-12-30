import * as React from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Spinner } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { AddDiskDialog, disksRead } from "./add-disk-dialog";
import { CapacityMeter } from "./capacity-meter";
import { formatBytes } from "./format";
import { MeshStorage } from "./mesh-storage";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue, StackRow } from "./rows";
import type { SettingsForm } from "./use-settings-form";
import { usePageRead, warm } from "./box-read";
import { storageRead, type Grow } from "./use-storage";
import { Page, type BlockMap } from "@/pages/page";

/* The disk: how big it is, what it holds, and the reserve; below it the
 * storage the paired boxes have together, which is part of the same block so
 * a page an administrator has changed shows it too. Sharing the disk lives
 * on the Market pane (pane-market.tsx), because lending disk to other boxes
 * and being paid for it are one decision, made on the market.
 * `form` stays in the props: Apply still writes every pane's slice at once. */
export interface StoragePaneProps {
  form: SettingsForm;
  storage: Grow;
}

/* The pane is src/pages/settings.storage.mdx, which places its one block;
 * an administrator may write around it (src/pages/README.md). */
export function StoragePane(props: StoragePaneProps) {
  return (
    <StorageContext.Provider value={props}>
      <Page id="settings.storage" blocks={STORAGE_BLOCKS} />
    </StorageContext.Provider>
  );
}

const StorageContext = React.createContext<StoragePaneProps | null>(null);

const STORAGE_BLOCKS: BlockMap<"settings.storage"> = {
  Disk() {
    const props = React.useContext(StorageContext);
    if (props === null) throw new Error("a storage block outside the Storage pane");
    return <Disk {...props} />;
  },
};

function Disk({ form, storage }: StoragePaneProps) {
  const t = useT();
  const { state } = usePageRead(storageRead);
  const [confirming, setConfirming] = React.useState(false);
  const [adding, setAdding] = React.useState(false);
  const titleId = React.useId();
  const bodyId = React.useId();

  /* The reserve comes from the box (GET /api/storage), so once it has been
   * claimed the button says so in every tab, after a reload too. Unknown is
   * not "available": the button stays off until the box reports space. */
  const reserve = state.facts.reserveBytes;
  const hasReserve = reserve !== null && reserve > 0;
  const spent = reserve === 0 && !storage.growing;

  return (
    <>
      <PaneSection title={t("panes.storage.disk")}>
        <Group>
          <StackRow>
            <CapacityMeter facts={state.facts} source={state.source} />
          </StackRow>

          <Row>
            <RowText
              title={t("panes.storage.held.title")}
              hint={t(spent ? "panes.storage.held.spent" : "panes.storage.held.detail")}
            />
            <div className="flex items-center gap-2.5">
              <RowValue>{reserve === null ? t("panes.storage.notReported") : formatBytes(reserve)}</RowValue>
              <Button
                variant="secondary"
                size="sm"
                disabled={form.locked || storage.growing || !hasReserve}
                onClick={() => setConfirming(true)}
              >
                {storage.growing ? <Spinner size={15} label={t("panes.storage.claiming")} /> : null}
                {storage.growing
                  ? t("panes.storage.claiming")
                  : spent
                    ? t("panes.storage.reserveUsed")
                    : t("panes.storage.useReserve")}
              </Button>
            </div>
          </Row>

          <Row>
            <RowText
              title={t("panes.storage.addDisk.row.title")}
              hint={t("panes.storage.addDisk.row.detail")}
            />
            <Button
              variant="secondary"
              size="sm"
              disabled={form.locked || storage.growing}
              onPointerEnter={() => warm(disksRead)}
              onFocus={() => warm(disksRead)}
              onClick={() => setAdding(true)}
              data-task="add-disk"
            >
              {t("panes.storage.addDisk.button")}
            </Button>
          </Row>
        </Group>
        <GroupCaption>{t("panes.storage.diskCaption")}</GroupCaption>
      </PaneSection>

      <AddDiskDialog
        open={adding}
        onClose={() => setAdding(false)}
        busy={storage.growing}
        onAdd={storage.addDisk}
      />

      <MeshStorage />

      <Dialog
        open={confirming}
        onOpenChange={setConfirming}
        labelledBy={titleId}
        describedBy={bodyId}
      >
        <DialogHeader>
          <DialogTitle id={titleId}>{t("panes.storage.dialogTitle")}</DialogTitle>
          <DialogDescription id={bodyId}>
            {reserve === null
              ? t("panes.storage.dialogUnknown")
              : t("panes.storage.dialogAdds", { size: formatBytes(reserve) })}{" "}
            {t("panes.storage.dialogTail")}
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button variant="ghost" onClick={() => setConfirming(false)}>
            {t("panes.storage.cancel")}
          </Button>
          <Button
            onClick={() => {
              setConfirming(false);
              storage.grow();
            }}
          >
            {t("panes.storage.useIt")}
          </Button>
        </DialogFooter>
      </Dialog>
    </>
  );
}

