import type * as React from "react";
import { useT } from "@/lib/i18n-react";
import type { StoreShare } from "../types";
import { CopyValue } from "./copy-value";
import { formatWhen, modeKey, shareValue } from "./shares";

/** What one share holds and how it travels, in a dialog: after making one,
 *  and after opening one somebody handed over. */
export function ShareFacts({ share }: { share: StoreShare }) {
  const t = useT();
  return (
    <dl className="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-6 gap-y-2.5 text-[13px]" data-testid="store-share-facts" data-mode={share.mode}>
      <Fact label={t("storeSharing.config.label")}>{share.item.name}</Fact>
      {share.item.summary !== "" && <Fact label={t("store.col.description")}>{share.item.summary}</Fact>}
      <Fact label={t(modeKey(share.mode))}>
        <span className="flex items-center gap-1.5">
          <code className="min-w-0 truncate font-mono text-[12.5px]" data-testid="store-share-value">
            {shareValue(share)}
          </code>
          <CopyValue value={shareValue(share)} what={t(modeKey(share.mode))} />
        </span>
      </Fact>
      <Fact label={t("storeSharing.col.created")}>{formatWhen(share.createdAt)}</Fact>
      {share.mode === "link" && (
        <Fact label={t("storeSharing.col.expires")}>
          {share.expiresAt === null ? t("storeSharing.expiry.never") : formatWhen(share.expiresAt)}
        </Fact>
      )}
    </dl>
  );
}

function Fact({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <>
      <dt className="text-muted">{label}</dt>
      <dd className="min-w-0 text-ink">{children}</dd>
    </>
  );
}
