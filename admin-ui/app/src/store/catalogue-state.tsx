import type * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Empty, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Alert as AlertIcon } from "@keyline-icons/react";
import type { StoreItem } from "./types";
import type { Catalogue } from "./use-catalogue";

/* What a catalogue shows around its rows: a sentence while the box has read
 * none of the sources yet, a line naming the sources that did not load, and a way to ask
 * them again. The rows that did load are never held back for the rest. */

export function CatalogueState({
  catalogue,
  items = catalogue.items,
  children,
}: {
  catalogue: Catalogue;
  /** The rows this page draws, when it shows only some of them. */
  items?: readonly StoreItem[] | null;
  children: (items: readonly StoreItem[]) => React.ReactNode;
}) {
  const t = useT();
  if (catalogue.failed && catalogue.answer === null) {
    return <RetryAlert variant="crit" text={t("store.failed")} onRetry={catalogue.retry} testId="store-failed" />;
  }
  return (
    <>
      {catalogue.unread.length > 0 && (
        <RetryAlert
          variant="warn"
          text={t("store.unread", { sources: catalogue.unread.join(", ") })}
          onRetry={catalogue.retry}
          disabled={catalogue.refreshing}
          testId="store-unread"
        />
      )}
      {items !== null && items.length > 0 ? (
        children(items)
      ) : items === null || catalogue.refreshing ? (
        <Empty className="min-h-64" role="status" data-testid="store-reading">
          <EmptyHeader>
            <EmptyTitle>{t("store.reading")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      ) : (
        <Empty className="min-h-64" data-testid="store-empty">
          <EmptyHeader>
            <EmptyTitle>{t("store.nothing")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      )}
    </>
  );
}

export function RetryAlert({
  variant,
  text,
  onRetry,
  disabled = false,
  testId,
}: {
  variant: "warn" | "crit";
  text: string;
  onRetry: () => void;
  disabled?: boolean;
  testId: string;
}) {
  const t = useT();
  return (
    <Alert variant={variant} data-testid={testId}>
      <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertDescription className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
        <span className="min-w-0 break-words">{text}</span>
        <Button size="xs" variant="secondary" disabled={disabled} onClick={onRetry} data-testid="store-retry">
          {t("store.retry")}
        </Button>
      </AlertDescription>
    </Alert>
  );
}
