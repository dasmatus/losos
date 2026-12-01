/* Store: system services section (system scope; administrators only).
 *
 * A searchable catalogue of services that can be added to this whole system
 * (listStoreServices), category filters on a shared ToggleGroup, a two-step
 * install dialog in the style of screens/settings/install-dialog.tsx, and an
 * installed list with removal (listStoreInstalled / removeStoreInstalled).
 *
 * ONE INSTALL = ONE SERVICE. Every installation is its own separate record;
 * the UI says so plainly, and each install goes through
 * installStoreItem({ itemId, target: "box", values }) exactly once. The
 * release name inside `values` names that one service.
 *
 * Admin-only inside the component: canSeeStoreSection(STORE_SERVICES_SECTION,
 * me) / me.admin. A non-admin renders nothing, even mounted directly.
 *
 * Nothing user-facing names a container runtime, an orchestrator or any of
 * their nouns (not Docker, not Podman, not a quadlet): a service is a
 * service; the catalogue is a catalogue.
 */

import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { Alert01Icon, Search01Icon } from "@hugeicons/core-free-icons";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from "@/components/ui/empty";
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field";
import { Input, MonoInput } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { toast } from "@/components/ui/toast";
import { useMe } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import {
  Group,
  GroupCaption,
  GroupTitle,
  PaneSection,
  StackRow,
} from "@/screens/settings/rows";
/* Simple configuration form, reusing the shared values-form patterns
 * (screens/settings/values-form): a `Changes` map keyed by `pathKey`, turned
 * back into a plain object with `changesToValues`. */
import {
  changesToValues,
  pathKey,
  type Changes,
  type Path,
} from "@/screens/settings/values-form";
import {
  installStoreItem,
  listStoreInstalled,
  listStoreServices,
  removeStoreInstalled,
} from "./api";
import { canSeeStoreSection, STORE_SERVICES_SECTION } from "./sections";
import type { StoreInstalled, StoreItem, StoreSectionProps } from "./types";

// ── Release name validation (same rule as screens/settings/install-dialog) ──

/** Lowercase letter, then up to 39 lowercase letters/digits/dashes, no
 *  trailing dash; max 40 characters total. */
const RELEASE_PATTERN = /^[a-z]([-a-z0-9]{0,38}[a-z0-9])?$/;

export function isValidReleaseName(name: string): boolean {
  return RELEASE_PATTERN.test(name);
}

/** A sensible starting release name from a service's display name. */
function suggestReleaseName(name: string): string {
  const slug = name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+/, "")
    .replace(/-+$/, "")
    .replace(/^[^a-z]+/, "");
  const trimmed = slug.slice(0, 40).replace(/-+$/, "");
  return trimmed.length > 0 ? trimmed : "service";
}

// ── Category filter ─────────────────────────────────────────────────────────

/** The "all categories" pseudo-value. */
const ALL_CATEGORIES = "";

/** Known category → typed i18n key. Unknown categories show verbatim
 *  (they are catalogue data, not authored text). */
const CATEGORY_LABEL_KEYS: Record<string, MessageKey> = {
  media: "storeServices.category.media",
  files: "storeServices.category.files",
  automation: "storeServices.category.automation",
};

function categoryOf(item: StoreItem): string {
  return item.category ?? "";
}

// ── Catalogue state (mirrors apps/your-apps.tsx) ────────────────────────────

type Listed<T> =
  { state: "loading" } | { state: "failed" } | { state: "ready"; items: T[] };

// ── The section ─────────────────────────────────────────────────────────────

export function StoreServicesSection({ active, disabled }: StoreSectionProps) {
  const t = useT();
  const me = useMe();
  // Admin-only inside the component, not only in the caller.
  const allowed =
    canSeeStoreSection(STORE_SERVICES_SECTION, me) && me?.admin === true;

  const [listed, setListed] = React.useState<Listed<StoreItem>>({
    state: "loading",
  });
  const [installed, setInstalled] = React.useState<Listed<StoreInstalled>>({
    state: "loading",
  });
  const [query, setQuery] = React.useState("");
  const [category, setCategory] = React.useState<string>(ALL_CATEGORIES);
  const [installing, setInstalling] = React.useState<StoreItem | null>(null);
  const [removingId, setRemovingId] = React.useState<string | null>(null);

  const loadCatalogue = React.useCallback(async (): Promise<void> => {
    try {
      const list = await listStoreServices();
      if (!Array.isArray(list.items)) throw new Error("no list");
      setListed({ state: "ready", items: list.items });
    } catch {
      setListed({ state: "failed" });
    }
  }, []);

  const loadInstalled = React.useCallback(async (): Promise<void> => {
    try {
      const list = await listStoreInstalled();
      if (!Array.isArray(list.items)) throw new Error("no list");
      const services = list.items.filter(
        (i) => i.kind === "service" && i.target === "box",
      );
      setInstalled({ state: "ready", items: services });
    } catch {
      setInstalled({ state: "failed" });
    }
  }, []);

  React.useEffect(() => {
    if (!active || !allowed) return;
    void loadCatalogue();
    void loadInstalled();
  }, [active, allowed, loadCatalogue, loadInstalled]);

  if (!allowed) return null;

  const items = listed.state === "ready" ? listed.items : [];

  // Categories present in the catalogue, sorted, after "All".
  const categories = Array.from(
    new Set(items.map(categoryOf).filter((c) => c.length > 0)),
  ).sort((a, b) => a.localeCompare(b));
  const activeCategory = categories.includes(category)
    ? category
    : ALL_CATEGORIES;

  const needle = query.trim().toLowerCase();
  const filtered = items.filter((item) => {
    if (
      activeCategory !== ALL_CATEGORIES &&
      categoryOf(item) !== activeCategory
    )
      return false;
    if (needle.length === 0) return true;
    return (
      item.name.toLowerCase().includes(needle) ||
      item.summary.toLowerCase().includes(needle) ||
      item.publisher.toLowerCase().includes(needle) ||
      categoryOf(item).toLowerCase().includes(needle)
    );
  });

  const installedItems = installed.state === "ready" ? installed.items : [];

  const remove = async (record: StoreInstalled): Promise<void> => {
    setRemovingId(record.id);
    try {
      await removeStoreInstalled(record.id);
      toast.success(t("storeServices.removedToast", { name: record.name }));
      await loadInstalled();
    } catch (error) {
      toast.error(
        t("storeServices.removeFailed"),
        error instanceof Error ? error.message : undefined,
        { help: "apps" },
      );
    } finally {
      setRemovingId(null);
    }
  };

  return (
    <PaneSection
      data-testid={STORE_SERVICES_SECTION.testId}
      data-scope={STORE_SERVICES_SECTION.scope}
    >
      <div className="flex flex-wrap items-center gap-2 pb-1.5">
        <GroupTitle className="pb-0" hint={t("storeServices.scopeHint")}>
          {t("storeServices.title")}
        </GroupTitle>
        <Badge variant="neutral">{t("store.scope.system")}</Badge>
      </div>
      <p className="sr-only">{t("storeServices.scopeHint")}</p>

      {/* Search */}
      <div className="flex flex-wrap items-center gap-2 pb-2">
        <label
          htmlFor={`${STORE_SERVICES_SECTION.testId}-search`}
          className="sr-only"
        >
          {t("storeServices.searchLabel")}
        </label>
        <div className="relative min-w-48 flex-1">
          <HugeiconsIcon
            icon={Search01Icon}
            size={15}
            strokeWidth={1.5}
            color="currentColor"
            className="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 text-faint"
            aria-hidden="true"
          />
          <Input
            id={`${STORE_SERVICES_SECTION.testId}-search`}
            type="search"
            value={query}
            disabled={disabled || listed.state !== "ready"}
            placeholder={t("storeServices.searchPlaceholder")}
            autoComplete="off"
            spellCheck={false}
            className="pl-8"
            data-testid="store-services-search"
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
      </div>

      {/* Category filters: shared ToggleGroup. */}
      {listed.state === "ready" && categories.length > 0 && (
        <div className="pb-2">
          <ToggleGroup
            value={activeCategory}
            onValueChange={setCategory}
            aria-label={t("storeServices.categoriesLabel")}
            data-testid="store-services-categories"
          >
            <ToggleGroupItem
              value={ALL_CATEGORIES}
              disabled={disabled}
              data-view="all"
              data-category="all"
            >
              {t("storeServices.category.all")}
            </ToggleGroupItem>
            {categories.map((cat) => {
              const key = CATEGORY_LABEL_KEYS[cat];
              return (
                <ToggleGroupItem
                  key={cat}
                  value={cat}
                  disabled={disabled}
                  data-view={cat}
                  data-category={cat}
                >
                  {key !== undefined ? t(key) : cat}
                </ToggleGroupItem>
              );
            })}
          </ToggleGroup>
        </div>
      )}

      {/* One install = one service. */}
      <GroupCaption data-testid="store-services-one-per-service">{t("storeServices.onePerService")}</GroupCaption>

      <Group>
        {listed.state === "loading" && (
          <StackRow last data-testid="store-services-loading">
            <Spinner
              label={t("storeServices.loading")}
              className="text-muted"
            />
          </StackRow>
        )}

        {listed.state === "failed" && (
          <StackRow last data-testid="store-services-failed">
            <Alert variant="crit">
              <HugeiconsIcon
                icon={Alert01Icon}
                strokeWidth={1.5}
                color="currentColor"
                aria-hidden="true"
              />
              <AlertDescription>
                <p>{t("storeServices.listFailed")}</p>
                <Button
                  size="xs"
                  variant="secondary"
                  className="mt-2"
                  data-testid="store-services-retry"
                  onClick={() => {
                    setListed({ state: "loading" });
                    void loadCatalogue();
                  }}
                >
                  {t("storeServices.retry")}
                </Button>
              </AlertDescription>
            </Alert>
          </StackRow>
        )}

        {listed.state === "ready" && filtered.length === 0 && (
          <StackRow last data-testid="store-services-empty">
            {items.length === 0 ? (
              <Empty
                className="bg-surface"
                data-testid="store-services-empty-catalogue"
              >
                <EmptyHeader>
                  <EmptyTitle>{t("storeServices.emptyTitle")}</EmptyTitle>
                  <EmptyDescription>
                    {t("storeServices.empty")}
                  </EmptyDescription>
                </EmptyHeader>
              </Empty>
            ) : (
              <p
                className="text-[12.5px] leading-snug text-muted"
                data-testid="store-services-no-matches"
              >
                {t("storeServices.noMatches")}
              </p>
            )}
          </StackRow>
        )}

        {listed.state === "ready" &&
          filtered.map((item, index) => (
            <ServiceRow
              key={item.id}
              item={item}
              last={index === filtered.length - 1}
              disabled={disabled}
              onInstall={() => setInstalling(item)}
            />
          ))}
      </Group>

      {/* ── Installed services ───────────────────────────────────────────── */}
      <div className="flex flex-wrap items-center gap-2 pt-5 pb-1.5">
        <GroupTitle className="pb-0">
          {t("storeServices.installedTitle")}
        </GroupTitle>
      </div>
      <Group data-testid="store-services-installed">
        {installed.state === "loading" && (
          <StackRow last data-testid="store-services-installed-loading">
            <Spinner
              label={t("storeServices.installedLoading")}
              className="text-muted"
            />
          </StackRow>
        )}
        {installed.state === "failed" && (
          <StackRow last data-testid="store-services-installed-failed">
            <Alert variant="crit">
              <HugeiconsIcon
                icon={Alert01Icon}
                strokeWidth={1.5}
                color="currentColor"
                aria-hidden="true"
              />
              <AlertDescription>
                <p>{t("storeServices.installedFailed")}</p>
                <Button
                  size="xs"
                  variant="secondary"
                  className="mt-2"
                  data-testid="store-services-installed-retry"
                  onClick={() => {
                    setInstalled({ state: "loading" });
                    void loadInstalled();
                  }}
                >
                  {t("storeServices.retry")}
                </Button>
              </AlertDescription>
            </Alert>
          </StackRow>
        )}
        {installed.state === "ready" && installedItems.length === 0 && (
          <StackRow last data-testid="store-services-installed-empty">
            <p className="text-[12.5px] leading-snug text-muted">
              {t("storeServices.installedEmpty")}
            </p>
          </StackRow>
        )}
        {installed.state === "ready" &&
          installedItems.map((record, index) => (
            <StackRow
              key={record.id}
              last={index === installedItems.length - 1}
              data-testid="store-service-installed"
            >
              <div
                className="flex flex-wrap items-center justify-between gap-3"
                data-installed-id={record.id}
              >
                <div className="min-w-0">
                  <p className="text-sm font-medium leading-snug text-ink">
                    {record.name}
                  </p>
                  <p className="mt-0.5 text-[12.5px] leading-snug text-muted">
                    {t("storeServices.publisher")}: {record.publisher}
                  </p>
                </div>
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={disabled || removingId === record.id}
                  data-testid="store-service-remove"
                  onClick={() => void remove(record)}
                >
                  {removingId === record.id && (
                    <Spinner size={14} label={t("storeServices.remove")} />
                  )}
                  {t("storeServices.remove")}
                </Button>
              </div>
            </StackRow>
          ))}
      </Group>

      <StoreServiceInstallDialog
        item={installing}
        disabled={disabled}
        onOpenChange={(open) => {
          if (!open) setInstalling(null);
        }}
        onInstalled={() => void loadInstalled()}
      />
    </PaneSection>
  );
}

// ── One catalogue row ───────────────────────────────────────────────────────

function ServiceRow({
  item,
  last,
  disabled,
  onInstall,
}: {
  item: StoreItem;
  last: boolean;
  disabled: boolean;
  onInstall: () => void;
}) {
  const t = useT();
  const cat = categoryOf(item);
  const catKey = CATEGORY_LABEL_KEYS[cat];
  return (
    <StackRow
      last={last}
      data-testid="store-service"
      data-service-id={item.id}
      data-verified={item.verified === true}
    >
      <div
        className="flex flex-wrap items-center justify-between gap-3"
        data-category={cat}
      >
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <p className="text-sm font-medium leading-snug text-ink">
              {item.name}
            </p>
            <Badge
              variant={item.verified === true ? "ok" : "neutral"}
              data-testid="store-service-verified"
            >
              {item.verified === true
                ? t("storeServices.verified")
                : t("storeServices.unverified")}
            </Badge>
          </div>
          <p className="mt-0.5 text-[12.5px] leading-snug text-muted">
            {item.summary}
          </p>
          <p className="mt-1 text-[12px] leading-snug text-faint">
            {t("storeServices.publisher")}: {item.publisher}
            {cat.length > 0 ? (
              <>
                {" · "}
                {t("storeServices.category")}:{" "}
                {catKey !== undefined ? t(catKey) : cat}
              </>
            ) : null}
          </p>
        </div>
        <Button
          size="sm"
          disabled={disabled}
          data-testid="store-service-install"
          onClick={onInstall}
        >
          {t("storeServices.install")}
        </Button>
      </div>
    </StackRow>
  );
}

// ── Two-step install dialog (screens/settings/install-dialog.tsx style) ─────

export interface StoreServiceInstallDialogProps {
  item: StoreItem | null;
  disabled: boolean;
  onOpenChange: (open: boolean) => void;
  onInstalled: () => void;
}

export function StoreServiceInstallDialog({
  item,
  disabled,
  onOpenChange,
  onInstalled,
}: StoreServiceInstallDialogProps) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const nameId = React.useId();

  const [step, setStep] = React.useState<"form" | "confirm">("form");
  const [release, setRelease] = React.useState("");
  const [rows, setRows] = React.useState<ConfigRow[]>([]);
  const [sending, setSending] = React.useState(false);
  const [refusal, setRefusal] = React.useState<string | null>(null);

  const open = item !== null;

  // A new target starts the dialog over.
  React.useEffect(() => {
    if (item === null) return;
    setStep("form");
    setRelease(suggestReleaseName(item.name));
    setRows([]);
    setSending(false);
    setRefusal(null);
  }, [item]);

  const releaseValid = isValidReleaseName(release);
  const busy = sending || disabled;

  const submit = async (): Promise<void> => {
    if (item === null || !releaseValid) return;
    setSending(true);
    setRefusal(null);
    try {
      // ONE INSTALL = ONE SERVICE. Exactly one installStoreItem call per
      // confirmation; target "box"; this service's own values only. The
      // release name names this one service.
      const values: Record<string, unknown> = {
        ...changesToValues(rowsToChanges(rows)),
        release,
      };
      await installStoreItem({ itemId: item.id, target: "box", values });
      toast.success(t("storeServices.installedToast", { name: release }));
      onOpenChange(false);
      onInstalled();
    } catch (error) {
      toast.error(
        t("storeServices.installFailed"),
        error instanceof Error ? error.message : undefined,
        { help: "apps" },
      );
      setRefusal(
        error instanceof Error
          ? error.message
          : t("storeServices.installFailed"),
      );
    } finally {
      setSending(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      dismissible={!sending}
      labelledBy={titleId}
      describedBy={bodyId}
      dialogClassName="w-[min(40rem,calc(100vw-2rem))]"
      className="flex flex-col"
      data-testid="store-service-install-dialog"
    >
      {item !== null && step === "form" && (
        <>
          <DialogHeader>
            <DialogTitle id={titleId}>
              {t("storeServices.install.title", { name: item.name })}
            </DialogTitle>
            <DialogDescription id={bodyId}>
              {t("storeServices.install.byline", { publisher: item.publisher })}
            </DialogDescription>
          </DialogHeader>
          <DialogBody className="flex min-h-0 flex-col gap-5 overflow-y-auto">
            {/* The validated release name for THIS one service. */}
            <Field>
              <FieldLabel htmlFor={nameId}>
                {t("storeServices.install.name")}
              </FieldLabel>
              <MonoInput
                id={nameId}
                value={release}
                maxLength={40}
                disabled={busy}
                aria-invalid={!releaseValid || undefined}
                data-testid="store-service-name"
                onChange={(event) =>
                  setRelease(event.target.value.toLowerCase())
                }
              />
              <FieldDescription>
                {t(
                  releaseValid
                    ? "storeServices.install.nameHint"
                    : "storeServices.install.nameInvalid",
                )}
              </FieldDescription>
            </Field>

            {/* One install = one service. */}
            <p
              className="text-[12.5px] leading-snug text-muted"
              data-testid="store-service-one-per-service"
            >
              {t("storeServices.onePerService")}
            </p>

            <ServiceConfigForm rows={rows} onChange={setRows} disabled={busy} />
          </DialogBody>
          <DialogFooter>
            <Button
              variant="ghost"
              disabled={sending}
              data-testid="store-service-cancel"
              onClick={() => onOpenChange(false)}
            >
              {t("storeServices.install.cancel")}
            </Button>
            <Button
              disabled={busy || !releaseValid}
              data-testid="store-service-continue"
              onClick={() => setStep("confirm")}
            >
              {t("storeServices.install.continue")}
            </Button>
          </DialogFooter>
        </>
      )}

      {item !== null && step === "confirm" && (
        <>
          <DialogHeader>
            <DialogTitle id={titleId}>
              {t("storeServices.install.confirmTitle", { name: release })}
            </DialogTitle>
            <DialogDescription id={bodyId}>
              {t("storeServices.install.confirmBody", {
                name: release,
                publisher: item.publisher,
              })}
            </DialogDescription>
          </DialogHeader>
          <DialogBody className="flex flex-col gap-3">
            {/* One install = one service. */}
            <p
              className="text-[12.5px] leading-snug text-muted"
              data-testid="store-service-one-per-service"
            >
              {t("storeServices.onePerService")}
            </p>
            {refusal !== null && (
              <Alert variant="crit">
                <HugeiconsIcon
                  icon={Alert01Icon}
                  strokeWidth={1.5}
                  color="currentColor"
                  aria-hidden="true"
                />
                <AlertDescription>{refusal}</AlertDescription>
              </Alert>
            )}
          </DialogBody>
          <DialogFooter>
            <Button
              variant="ghost"
              disabled={sending}
              data-testid="store-service-back"
              onClick={() => setStep("form")}
            >
              {t("storeServices.install.back")}
            </Button>
            <Button
              disabled={busy || !releaseValid}
              data-testid="store-service-confirm"
              onClick={() => void submit()}
            >
              {sending && (
                <Spinner size={14} label={t("storeServices.install.sending")} />
              )}
              {sending
                ? t("storeServices.install.sending")
                : t("storeServices.install.confirm")}
            </Button>
          </DialogFooter>
        </>
      )}
    </Dialog>
  );
}

// ── Simple configuration form (screens/settings/values-form patterns) ───────

interface ConfigRow {
  id: string;
  key: string;
  value: string;
}

/** Rows → `Changes`, keyed by `pathKey([key])`, empty keys dropped. */
function rowsToChanges(rows: readonly ConfigRow[]): Changes {
  const out = new Map<string, unknown>();
  for (const row of rows) {
    const key = row.key.trim();
    if (key.length === 0) continue;
    const path: Path = [key];
    out.set(pathKey(path), row.value);
  }
  return out;
}

let configRowSeq = 0;
function newRow(): ConfigRow {
  configRowSeq += 1;
  return { id: `cfg-${configRowSeq}`, key: "", value: "" };
}

function ServiceConfigForm({
  rows,
  onChange,
  disabled,
}: {
  rows: readonly ConfigRow[];
  onChange: (rows: ConfigRow[]) => void;
  disabled: boolean;
}) {
  const t = useT();

  const update = (id: string, patch: Partial<ConfigRow>): void => {
    onChange(rows.map((row) => (row.id === id ? { ...row, ...patch } : row)));
  };

  return (
    <fieldset className="flex flex-col gap-2" disabled={disabled}>
      <legend className="mb-1 text-sm font-medium text-ink">
        {t("storeServices.install.configuration")}
      </legend>
      {rows.length === 0 && (
        <p
          className="text-[12.5px] leading-snug text-muted"
          data-testid="store-service-config-empty"
        >
          {t("storeServices.install.noConfig")}
        </p>
      )}
      {rows.map((row) => (
        <div
          key={row.id}
          className="flex items-end gap-2"
          data-testid="store-service-config-row"
        >
          <label className="flex min-w-0 flex-1 flex-col gap-1">
            <span className="text-[12px] text-muted">
              {t("storeServices.install.key")}
            </span>
            <Input
              value={row.key}
              autoComplete="off"
              spellCheck={false}
              className="h-8 font-mono text-[12.5px]"
              data-testid="store-service-config-key"
              onChange={(event) => update(row.id, { key: event.target.value })}
            />
          </label>
          <label className="flex min-w-0 flex-1 flex-col gap-1">
            <span className="text-[12px] text-muted">
              {t("storeServices.install.value")}
            </span>
            <Input
              value={row.value}
              autoComplete="off"
              spellCheck={false}
              className="h-8 font-mono text-[12.5px]"
              data-testid="store-service-config-value"
              onChange={(event) =>
                update(row.id, { value: event.target.value })
              }
            />
          </label>
          <Button
            type="button"
            size="sm"
            variant="ghost"
            disabled={disabled}
            data-testid="store-service-config-remove"
            onClick={() => onChange(rows.filter((r) => r.id !== row.id))}
          >
            {t("storeServices.install.removeField")}
          </Button>
        </div>
      ))}
      <Button
        type="button"
        size="sm"
        variant="secondary"
        className="self-start"
        disabled={disabled}
        data-testid="store-service-config-add"
        onClick={() => onChange([...rows, newRow()])}
      >
        {t("storeServices.install.addField")}
      </Button>
      <p className="text-[12px] leading-snug text-muted">
        {t("storeServices.install.configurationCaption")}
      </p>
    </fieldset>
  );
}
