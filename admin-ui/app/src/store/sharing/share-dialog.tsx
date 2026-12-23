import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { useT } from "@/lib/i18n-react";
import { createStoreShare } from "../api";
import type { StoreShare, StoreShareRequest } from "../types";
import { expiryAt, isGitAddress } from "./configs";
import { emptyDraft, ShareForm, type ShareDraft } from "./share-form";
import { ShareFacts } from "./share-facts";
import { messageOf } from "./shares";
import { useConfigs } from "./use-configs";

/* Shares one of the box's configs, then shows the link or the repository to
 * hand over. Administrators only. */

export function ShareDialog({ open, onClose, onShared }: { open: boolean; onClose: () => void; onShared: () => void }) {
  const t = useT();
  const titleId = React.useId();
  const configs = useConfigs(open);
  const [draft, setDraft] = React.useState<ShareDraft>(emptyDraft);
  const [sending, setSending] = React.useState(false);
  const [wrong, setWrong] = React.useState<string | null>(null);
  const [made, setMade] = React.useState<StoreShare | null>(null);
  React.useEffect(() => {
    if (!open) return;
    setDraft(emptyDraft());
    setWrong(null);
    setMade(null);
  }, [open]);

  const config = configs.options?.find((option) => option.id === draft.config) ?? configs.options?.[0];
  const repo = draft.repo.trim();
  const ready = config !== undefined && (draft.mode === "link" || isGitAddress(repo));

  const share = async (): Promise<void> => {
    if (config === undefined) return;
    setSending(true);
    setWrong(null);
    try {
      const request: StoreShareRequest =
        draft.mode === "link"
          ? { itemId: config.id, mode: "link", expiresAt: expiryAt(draft.expiry) }
          : { itemId: config.id, mode: "repos", repoUrl: repo };
      setMade(await createStoreShare(request));
      onShared();
    } catch (error) {
      setWrong(messageOf(error));
    } finally {
      setSending(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => next || onClose()}
      dismissible={!sending}
      labelledBy={titleId}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
      data-testid="store-share-dialog"
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t(made === null ? "storeSharing.shareTitle" : "storeSharing.created.title")}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        {made !== null ? (
          <ShareFacts share={made} />
        ) : (
          <ShareForm configs={configs} picked={config?.id ?? ""} draft={draft} disabled={sending} onChange={setDraft} />
        )}
        {wrong !== null && (
          <Alert variant="crit" data-testid="store-share-failed">
            <AlertDescription>{wrong}</AlertDescription>
          </Alert>
        )}
      </DialogBody>
      <DialogFooter>
        <Button variant={made === null ? "ghost" : "primary"} disabled={sending} onClick={onClose}>
          {t(made === null ? "store.cancel" : "store.close")}
        </Button>
        {made === null && (
          <Button disabled={sending || !ready} onClick={() => void share()} data-testid="store-share-create">
            {t(sending ? "storeSharing.creating" : "storeSharing.create")}
          </Button>
        )}
      </DialogFooter>
    </Dialog>
  );
}
