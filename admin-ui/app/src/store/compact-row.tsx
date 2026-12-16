/* One compact Apps-store row: icon tile, name, one truncated line, action.
 * Two of these sit in a column on a wide pane. */

import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { StoreInstalled, StoreItem, StoreKind } from "./types";
import { KeylineIcon } from "@/lib/icon";
import { CircleCheck } from "@keyline-icons/react";

export function StoreGrid({ children }: { children: React.ReactNode }) {
  return <ul className="grid grid-cols-1 gap-1 sm:grid-cols-2">{children}</ul>;
}

function tileLetter(name: string): string {
  const letter = name.trim().charAt(0);
  return letter === "" ? "?" : letter.toLocaleUpperCase();
}

export function StoreCompactRow({
  item,
  installed,
  busy,
  disabled,
  testId,
  installTestId,
  removeTestId,
  onInstall,
  onRemove,
  installedAction,
}: {
  item: StoreItem;
  installed: StoreInstalled | undefined;
  busy: boolean;
  disabled: boolean;
  testId: string;
  installTestId: string;
  removeTestId: string;
  onInstall: () => void;
  onRemove?: () => void;
  /** What an installed row offers beside its mark, such as opening the
   *  folder it landed in. */
  installedAction?: React.ReactNode;
}) {
  const t = useT();
  const connected = installed !== undefined;
  const action = actionCopy(item.kind, connected);
  return (
    <li
      data-testid={testId}
      data-item-id={item.id}
      data-kind={item.kind}
      data-category={item.category ?? ""}
      data-publisher={item.publisher}
      data-source={item.source}
      data-verified={item.verified === true}
      data-installed={connected}
      data-install-id={installed?.id ?? ""}
      className="flex min-h-12 items-center gap-3 rounded-control px-2 py-1.5 hover:bg-sunk"
    >
      <StoreTile name={item.name} src={item.iconUrl} />
      <div className="min-w-0 flex-1">
        <Hint text={item.summary} focusable={false}>
          <p className="truncate text-sm font-medium leading-snug text-ink">{item.name}</p>
        </Hint>
        <p className="truncate text-[11.5px] leading-snug text-faint">
          {item.publisher}
          {item.verified === true ? (
            <span className="sr-only" data-testid={verifiedTestId(item.kind)}>
              {item.source}
            </span>
          ) : (
            <>
              {" · "}
              <span data-testid={verifiedTestId(item.kind)}>{t("store.unverified")}</span>
            </>
          )}
        </p>
      </div>
      {connected ? (
        <div className="flex shrink-0 items-center gap-1">
          <span className="inline-flex items-center gap-1 text-[12.5px] text-ok">
            <KeylineIcon icon={CircleCheck} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("store.installed")}
          </span>
          {installedAction}
          {onRemove !== undefined && (
            <Button
              size="sm"
              variant="ghost"
              disabled={disabled || busy}
              onClick={onRemove}
              data-testid={removeTestId}
            >
              {busy && <Spinner size={12} label={t("store.removing")} />}
              {t("store.remove")}
            </Button>
          )}
        </div>
      ) : (
        <Button
          size="sm"
          variant="secondary"
          disabled={disabled || busy}
          onClick={onInstall}
          aria-label={t("install.buttonLabel", { name: item.name })}
          data-testid={installTestId}
        >
          {busy && <Spinner size={12} label={t("store.installing")} />}
          {t(action)}
        </Button>
      )}
    </li>
  );
}

function actionCopy(kind: StoreKind, connected: boolean): "store.installed" | "store.connect" | "store.install" {
  if (connected) return "store.installed";
  if (kind === "mcp") return "store.connect";
  return "store.install";
}

function verifiedTestId(kind: StoreKind): string {
  return kind === "service" ? "store-service-verified" : "store-mcp-verified";
}

function usableIcon(src: string | undefined): boolean {
  if (src === undefined || src === "") return false;
  return src.startsWith("data:") || src.startsWith("blob:") || src.startsWith("/");
}

function StoreTile({ name, src }: { name: string; src: string | undefined }) {
  const [failed, setFailed] = React.useState(false);
  if (src !== undefined && usableIcon(src) && !failed) {
    return (
      <img
        src={src}
        alt=""
        className="size-9 shrink-0 rounded-control border border-line bg-sunk object-cover"
        onError={() => setFailed(true)}
      />
    );
  }
  return (
    <span
      aria-hidden="true"
      className={cn(
        "grid size-9 shrink-0 place-items-center rounded-control border border-line bg-sunk",
        "text-[13px] font-semibold text-ink",
      )}
    >
      {tileLetter(name)}
    </span>
  );
}
