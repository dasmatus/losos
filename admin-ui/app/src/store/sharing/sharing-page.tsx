import * as React from "react";
import { PageHeader } from "@/components/page-header";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Link as LinkIcon, Plus } from "@keyline-icons/react";
import { pageRead, usePageRead, warm } from "@/screens/settings/box-read";
import { deleteStoreShare, listStoreShares } from "../api";
import { RetryAlert } from "../catalogue-state";
import { useShop } from "../shop";
import type { StoreShare } from "../types";
import { useStoreActions } from "../use-store-actions";
import { CopyValue } from "./copy-value";
import { OpenShareDialog } from "./open-share-dialog";
import { ShareDialog } from "./share-dialog";
import { configsRead } from "./use-configs";
import { formatWhen, messageOf, modeKey, repoName, shareValue } from "./shares";

/* The configs this box shares. An administrator shares one and takes it
 * back; anyone may open a share they were handed. */

interface Shares {
  /** Null when the box never answered. */
  shares: readonly StoreShare[] | null;
  failed: boolean;
}

export const sharesRead = pageRead<Shares>("store shares", {
  ask: async () => {
    const { shares } = await listStoreShares();
    return { shares: Array.isArray(shares) ? shares : [], failed: false };
  },
  refused: (_error, last) => ({ shares: last?.shares ?? null, failed: true }),
});

export function SharingPage() {
  const t = useT();
  const shop = useShop();
  const { state: { shares, failed }, refresh: load } = usePageRead(sharesRead);
  const [dialog, setDialog] = React.useState<"share" | "open" | null>(null);

  const revoke = async (share: StoreShare): Promise<void> => {
    try {
      await deleteStoreShare(share.token);
      toast.success(t("storeSharing.revoked", { name: share.item.name }));
      load();
    } catch (error) {
      toast.error(t("storeSharing.revokeFailed", { name: share.item.name }), messageOf(error), { help: "apps" });
    }
  };

  useStoreActions(null, null, [
    { id: "store-share", title: t("storeSharing.shareTitle"), icon: Plus, hidden: shop.disabled || !shop.admin, run: () => setDialog("share") },
    { id: "store-share-open", title: t("storeSharing.open"), icon: LinkIcon, hidden: shop.disabled, run: () => setDialog("open") },
  ]);

  return (
    <>
      <PageHeader title={t("store.view.sharing")} hint={t("storeSharing.intro")}>
        <Button size="sm" variant="secondary" disabled={shop.disabled} onClick={() => setDialog("open")} data-testid="store-share-open">
          {t("storeSharing.open")}
        </Button>
        {shop.admin && (
          <Button size="sm" disabled={shop.disabled} onPointerEnter={() => warm(configsRead)} onFocus={() => warm(configsRead)} onClick={() => setDialog("share")} data-testid="store-share-new">
            <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("storeSharing.shareTitle")}
          </Button>
        )}
      </PageHeader>
      {failed || shares === null ? (
        <RetryAlert variant="crit" text={t("storeSharing.list.failed")} onRetry={load} testId="store-failed" />
      ) : shares.length === 0 ? (
        <Empty className="min-h-64" data-testid="store-empty">
          <EmptyHeader>
            <EmptyTitle>{t("storeSharing.list.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("storeSharing.list.emptyBody")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        <ShareTable shares={shares} onRevoke={shop.admin && !shop.disabled ? (share) => void revoke(share) : null} />
      )}
      <ShareDialog open={dialog === "share"} onClose={() => setDialog(null)} onShared={load} />
      <OpenShareDialog open={dialog === "open"} onClose={() => setDialog(null)} />
    </>
  );
}

function ShareTable({ shares, onRevoke }: { shares: readonly StoreShare[]; onRevoke: ((share: StoreShare) => void) | null }) {
  const t = useT();
  return (
    <Table data-testid="store-shares">
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead>{t("store.col.name")}</TableHead>
          <TableHead className="max-sm:hidden">{t("storeSharing.col.through")}</TableHead>
          <TableHead className="max-md:hidden">{t("storeSharing.col.created")}</TableHead>
          <TableHead className="max-md:hidden">{t("storeSharing.col.expires")}</TableHead>
          <TableHead>
            <span className="sr-only">{t("store.col.actions")}</span>
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {shares.map((share) => (
          <TableRow key={share.token} data-testid="store-share" data-mode={share.mode} data-token={share.token}>
            <TableCell className="w-full max-w-56 truncate font-medium">{share.item.name}</TableCell>
            <TableCell className="max-w-52 truncate text-muted max-sm:hidden">
              {share.mode === "repos" ? repoName(share.repoUrl ?? "") : t(modeKey(share.mode))}
            </TableCell>
            <TableCell className="text-muted max-md:hidden">{formatWhen(share.createdAt)}</TableCell>
            <TableCell className="text-muted max-md:hidden">
              {share.expiresAt === null ? t("storeSharing.expiry.never") : formatWhen(share.expiresAt)}
            </TableCell>
            <TableCell className="py-1.5 text-right">
              <span className="inline-flex items-center gap-1.5">
                <CopyValue value={shareValue(share)} what={t(modeKey(share.mode))} />
                {onRevoke !== null && (
                  <Button size="sm" variant="ghost" onClick={() => onRevoke(share)} data-testid="store-share-revoke">
                    {t("storeSharing.revoke")}
                  </Button>
                )}
              </span>
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
