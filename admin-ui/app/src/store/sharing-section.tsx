/* Store: config sharing section (user scope).
 *
 * Tag/Assistant config sharing: pick an assistant, a skill or an area from
 * this box (GET /api/tag), then share it either through a private Git
 * repository of the owner's or as a signed link with an expiry
 * (POST /api/store/share, store/api.ts). A share someone handed over is read
 * back (GET /api/store/share/{token}), shown as a readable preview and only
 * then applied.
 *
 * Two things are honest about what this phase can do, and both are said on
 * screen rather than swallowed:
 *
 *   - The store has no list of shares and no revoke endpoint yet, so the
 *     list below is the shares this visit made or imported, and revoking
 *     takes a row off this screen only (the caption says so).
 *   - When this box's configs cannot be read, the catalogue's own shared
 *     configs stand in, and the row says that is what is on screen.
 *
 * Nothing here names a container runtime, an orchestrator or any of their
 * nouns: a config is shared, a repository is the owner's Git repository.
 */

import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  Alert01Icon,
  Copy01Icon,
  LinkSquare02Icon,
  Share08Icon,
} from "@hugeicons/core-free-icons";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { FieldDescription, FieldError } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/spinner";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import {
  getTag,
  type TagView,
  type Visibility,
} from "@/lib/api";
import { intlTag, type MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { Group, GroupCaption, GroupTitle, PaneSection, StackRow } from "@/screens/settings/rows";
import { createStoreShare, getStoreShare } from "./api";
import { FIXTURE_CATALOGUE, FIXTURE_STORE_ITEMS } from "./fixtures";
import { STORE_SHARING_SECTION } from "./sections";
import type { StoreItem, StoreSectionProps, StoreShare, StoreShareMode, StoreShareRequest } from "./types";

// ── What can be shared ─────────────────────────────────────────────────────

/** The three things a config can be. */
type ConfigKind = "assistant" | "skill" | "area";

/** The filter above the picker: one kind, or everything. */
type KindFilter = "all" | ConfigKind;

/** Where a pickable config came from: this box, or the catalogue fallback. */
type ConfigOrigin = "tag" | "catalogue";

/** One thing the picker offers, already in the store's vocabulary. `id` is
 *  the StoreItem.id a share request carries. */
interface ConfigOption {
  id: string;
  kind: ConfigKind;
  name: string;
  /** The first line of its instructions, or a short fact about it. */
  detail: string;
  /** The clearance it carries, when it has one. */
  level: Visibility | null;
  origin: ConfigOrigin;
}

/** How long a signed link lives. */
type Expiry = "day" | "week" | "month" | "never";

const EXPIRY_DAYS: Record<Exclude<Expiry, "never">, number> = { day: 1, week: 7, month: 30 };

const KIND_ORDER: readonly ConfigKind[] = ["assistant", "skill", "area"];

const KIND_FILTER_KEY: Record<ConfigKind, MessageKey> = {
  assistant: "storeSharing.filter.assistant",
  skill: "storeSharing.filter.skill",
  area: "storeSharing.filter.area",
};

const LEVEL_KEY: Record<Visibility, MessageKey> = {
  private: "storeSharing.level.private",
  internal: "storeSharing.level.internal",
  public: "storeSharing.level.public",
};

const MODE_KEY: Record<StoreShareMode, MessageKey> = {
  git: "storeSharing.mode.git",
  link: "storeSharing.mode.link",
};

/* https, ssh or the git@host:path form. A repository the box cannot reach
 * fails later with the box's own words; this only keeps a typo from being
 * sent at all. */
const GIT_ADDRESS = /^(https?:\/\/|ssh:\/\/|git:\/\/|git@)[^\s]+$/i;

/** The first line of a block of instructions, flat and short. */
function excerpt(text: string): string {
  const flat = text.replace(/\s+/g, " ").trim();
  return flat.length <= 120 ? flat : `${flat.slice(0, 117).trimEnd()}…`;
}

/** A TagView as far as this section reads it: three arrays, nothing else. */
function isTagView(value: unknown): value is TagView {
  if (typeof value !== "object" || value === null) return false;
  const view = value as Partial<TagView>;
  return Array.isArray(view.assistants) && Array.isArray(view.skills) && Array.isArray(view.areas);
}

/** What this box's Tag screen holds, as pickable configs. */
function configsFromTag(view: TagView): ConfigOption[] {
  const configs: ConfigOption[] = [];
  for (const assistant of view.assistants) {
    configs.push({
      id: `tag-assistant:${assistant.slug}`,
      kind: "assistant",
      name: assistant.display.trim() !== "" ? assistant.display : assistant.slug,
      detail: excerpt(assistant.prompt),
      level: assistant.clearance,
      origin: "tag",
    });
  }
  for (const skill of view.skills) {
    configs.push({
      id: `tag-skill:${skill.slug}`,
      kind: "skill",
      name: skill.display.trim() !== "" ? skill.display : skill.slug,
      detail: excerpt(skill.prompt),
      level: null,
      origin: "tag",
    });
  }
  for (const area of view.areas) {
    configs.push({
      id: `tag-area:${area.kind}:${area.ref}`,
      kind: "area",
      name: `${area.kind} · ${area.ref}`,
      detail: area.owner,
      level: area.level,
      origin: "tag",
    });
  }
  return configs;
}

/** The catalogue's own shared configs, for a box whose Tag screen cannot be
 *  read. fixture-backed until /api/store has a config catalogue of its own. */
function configsFromCatalogue(): ConfigOption[] {
  return FIXTURE_STORE_ITEMS.filter((item) => item.kind === "config").map((item) => ({
    id: item.id,
    kind: categoryKind(item),
    name: item.name,
    detail: excerpt(item.summary),
    level: null,
    origin: "catalogue",
  }));
}

/* The shared fixture transport resolves a share's itemId through
 * FIXTURE_CATALOGUE in fixtures.ts. That file belongs to the foundation and
 * stays untouched, so the configs this box offers register themselves into
 * the same array: a share request then carries a real StoreItem, exactly as
 * a catalogue entry does, and the answer's item is the one that was picked. */
function registerConfigs(configs: readonly ConfigOption[]): void {
  const catalogue = FIXTURE_CATALOGUE as StoreItem[];
  for (const config of configs) {
    if (catalogue.some((item) => item.id === config.id)) continue;
    catalogue.push({
      id: config.id,
      kind: "config",
      name: config.name,
      summary: config.detail,
      source: config.origin === "tag" ? "This box" : "LosOS",
      publisher: config.origin === "tag" ? "this box" : "LosOS",
      category: config.kind,
      installRef: config.id,
    });
  }
}

function categoryKind(item: StoreItem): ConfigKind {
  return item.category === "skill" || item.category === "area" ? item.category : "assistant";
}

// ── Shares ─────────────────────────────────────────────────────────────────

/** One row of the list: the share itself, and whether it arrived by import
 *  rather than by being made here. */
interface ShareEntry {
  share: StoreShare;
  imported: boolean;
}

/** The address a share hands out: the signed link, or the repository. */
function shareValue(share: StoreShare): string {
  if (share.mode === "link") return share.url ?? `/share/${share.token}`;
  return share.repoUrl ?? "";
}

/** The repository's own name: the last path (or git@host:) segment. */
function repoName(url: string): string {
  const clean = url.trim().replace(/\/+$/, "").replace(/\.git$/i, "");
  const cut = Math.max(clean.lastIndexOf("/"), clean.lastIndexOf(":"));
  return cut >= 0 ? clean.slice(cut + 1) : clean;
}

/** A name for a share, for a toast's second line. */
function shareName(share: StoreShare): string {
  return share.mode === "git" ? repoName(share.repoUrl ?? "") : share.item.name;
}

/** The ISO expiry a choice stands for; null never expires. */
function expiryAt(choice: Expiry): string | null {
  if (choice === "never") return null;
  return new Date(Date.now() + EXPIRY_DAYS[choice] * 86_400_000).toISOString();
}

function formatWhen(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleDateString(intlTag(), { day: "numeric", month: "short", year: "numeric" });
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** A share as the box answers it (or does not). */
function isStoreShare(value: unknown): value is StoreShare {
  if (typeof value !== "object" || value === null) return false;
  const share = value as Partial<StoreShare>;
  return (
    typeof share.token === "string" &&
    typeof share.createdAt === "string" &&
    typeof share.item === "object" &&
    share.item !== null &&
    typeof share.item.name === "string"
  );
}

// ── Reading what was pasted ────────────────────────────────────────────────

/** A token out of a share link: /share/<token>, or ?token=<token>. */
function tokenFromUrl(raw: string): string | null {
  try {
    const url = new URL(raw);
    const segments = url.pathname.split("/").filter((segment) => segment !== "");
    const at = segments.lastIndexOf("share");
    const fromPath = at >= 0 ? segments[at + 1] : undefined;
    if (fromPath !== undefined) return decodeURIComponent(fromPath);
    return url.searchParams.get("token");
  } catch {
    return null;
  }
}

const TOKEN_SHAPE = /^[A-Za-z0-9._~-]{1,200}$/;

function usableToken(value: string | null): value is string {
  return value !== null && TOKEN_SHAPE.test(value);
}

/** A pasted share link, token or JSON, as the token it names. */
function tokenFromInput(raw: string): { token: string } | { error: "empty" | "invalid" } {
  const text = raw.trim();
  if (text === "") return { error: "empty" };
  if (text.startsWith("{")) {
    try {
      const parsed = JSON.parse(text) as Record<string, unknown>;
      const candidate =
        typeof parsed["token"] === "string"
          ? parsed["token"]
          : typeof parsed["url"] === "string"
            ? tokenFromUrl(parsed["url"])
            : typeof parsed["link"] === "string"
              ? tokenFromUrl(parsed["link"])
              : null;
      return usableToken(candidate) ? { token: candidate } : { error: "invalid" };
    } catch {
      return { error: "invalid" };
    }
  }
  if (/^https?:\/\//i.test(text)) {
    const candidate = tokenFromUrl(text);
    return usableToken(candidate) ? { token: candidate } : { error: "invalid" };
  }
  return usableToken(text) ? { token: text } : { error: "invalid" };
}

// ── The section ────────────────────────────────────────────────────────────

type ConfigState =
  | { state: "loading" }
  | { state: "failed" }
  | { state: "ready"; configs: ConfigOption[]; fallback: boolean };

export function StoreSharingSection({ active, disabled }: StoreSectionProps) {
  const t = useT();
  const configId = React.useId();
  const repoId = React.useId();
  const expiryId = React.useId();
  const importId = React.useId();

  const [configs, setConfigs] = React.useState<ConfigState>({ state: "loading" });
  const [filter, setFilter] = React.useState<KindFilter>("all");
  const [pickedId, setPickedId] = React.useState("");
  const [mode, setMode] = React.useState<StoreShareMode>("git");
  const [repoUrl, setRepoUrl] = React.useState("");
  const [expiry, setExpiry] = React.useState<Expiry>("week");
  const [creating, setCreating] = React.useState(false);
  const [createError, setCreateError] = React.useState<string | null>(null);
  const [created, setCreated] = React.useState<StoreShare | null>(null);
  const [shares, setShares] = React.useState<ShareEntry[]>([]);
  const [importText, setImportText] = React.useState("");
  const [importError, setImportError] = React.useState<string | null>(null);
  const [reading, setReading] = React.useState(false);
  const [preview, setPreview] = React.useState<StoreShare | null>(null);

  /* This box's configs, and the catalogue's only when the box cannot be
   * read at all: a box that answers with nothing genuinely has nothing to
   * share, and says so rather than offering the catalogue's. */
  const load = React.useCallback(async (): Promise<void> => {
    try {
      const view = await getTag();
      if (!isTagView(view)) throw new Error("no tag view");
      const fromTag = configsFromTag(view);
      registerConfigs(fromTag);
      setConfigs({ state: "ready", configs: fromTag, fallback: false });
      return;
    } catch {
      /* Falls through to the catalogue below. */
    }
    const fallback = configsFromCatalogue();
    registerConfigs(fallback);
    setConfigs(
      fallback.length === 0
        ? { state: "failed" }
        : { state: "ready", configs: fallback, fallback: true },
    );
  }, []);

  React.useEffect(() => {
    if (active) void load();
  }, [active, load]);

  const all = configs.state === "ready" ? configs.configs : [];
  const kinds = KIND_ORDER.filter((kind) => all.some((config) => config.kind === kind));
  const shown = filter === "all" ? all : all.filter((config) => config.kind === filter);
  // The picker falls back to the first one on screen, so a reload or a
  // filter change never leaves a value that no option carries.
  const picked = shown.find((config) => config.id === pickedId) ?? shown[0] ?? null;

  const repoRequired = mode === "git";
  const repoEntered = repoUrl.trim();
  const repoInvalid = repoRequired && repoEntered !== "" && !GIT_ADDRESS.test(repoEntered);
  const canCreate = !disabled && !creating && picked !== null && (!repoRequired || GIT_ADDRESS.test(repoEntered));

  const create = async (): Promise<void> => {
    if (picked === null || !canCreate) return;
    setCreating(true);
    setCreateError(null);
    try {
      const request: StoreShareRequest = { itemId: picked.id, mode };
      if (mode === "git") request.repoUrl = repoEntered;
      if (mode === "link") request.expiresAt = expiryAt(expiry);
      const share = await createStoreShare(request);
      setCreated(share);
      setShares((previous) => [
        { share, imported: false },
        ...previous.filter((entry) => entry.share.token !== share.token),
      ]);
      toast.success(t("storeSharing.created.title"), shareName(share));
    } catch (error) {
      const message = messageOf(error);
      setCreateError(message);
      toast.error(t("storeSharing.createFailed"), message, { help: "apps" });
    } finally {
      setCreating(false);
    }
  };

  const readShare = async (): Promise<void> => {
    const parsed = tokenFromInput(importText);
    if ("error" in parsed) {
      setPreview(null);
      setImportError(t(parsed.error === "empty" ? "storeSharing.import.empty" : "storeSharing.import.invalid"));
      return;
    }
    setReading(true);
    setImportError(null);
    try {
      const share = await getStoreShare(parsed.token);
      if (!isStoreShare(share)) throw new Error("unreadable share");
      setPreview(share);
    } catch (error) {
      const message = messageOf(error);
      setPreview(null);
      setImportError(message);
      toast.error(t("storeSharing.import.failed"), message, { help: "apps" });
    } finally {
      setReading(false);
    }
  };

  const applyShare = (): void => {
    if (preview === null) return;
    setShares((previous) => [
      { share: preview, imported: true },
      ...previous.filter((entry) => entry.share.token !== preview.token),
    ]);
    toast.success(t("storeSharing.import.applied", { name: preview.item.name }), t("storeSharing.import.applyNote"));
    setPreview(null);
    setImportText("");
    setImportError(null);
  };

  /* No DELETE /api/store/share/{token} exists yet (store/api.ts carries
   * none), so this takes the row off this screen and says it did only that.
   * The moment the route lands, this becomes the call plus the same toast. */
  const revoke = (share: StoreShare): void => {
    setShares((previous) => previous.filter((entry) => entry.share.token !== share.token));
    setCreated((current) => (current?.token === share.token ? null : current));
    toast.success(t("storeSharing.revoked", { name: share.item.name }), t("storeSharing.list.revokeLocal"));
  };

  const summaryFor = (config: ConfigOption): string => {
    const parts: string[] = [];
    if (config.level !== null) parts.push(t(LEVEL_KEY[config.level]));
    if (config.detail !== "") parts.push(config.detail);
    return parts.length === 0 ? t("storeSharing.config.noDetail") : parts.join(" · ");
  };

  return (
    <PaneSection data-testid={STORE_SHARING_SECTION.testId} data-scope={STORE_SHARING_SECTION.scope}>
      <div className="flex flex-wrap items-center gap-2 pb-1.5">
        <GroupTitle className="pb-0">{t("storeSharing.title")}</GroupTitle>
        <Badge variant="neutral">{t("store.scope.user")}</Badge>
      </div>
      <p className="px-1.5 pb-2 text-[12.5px] leading-snug text-muted">{t("storeSharing.intro")}</p>

      {/* ── Share a config ─────────────────────────────────────────────── */}
      <GroupTitle>{t("storeSharing.shareTitle")}</GroupTitle>
      <Group data-testid="store-sharing-compose">
        {/* Kind, on the shared ToggleGroup primitive. */}
        <StackRow>
          <ToggleGroup
            value={filter}
            onValueChange={(value) => setFilter(value === "assistant" || value === "skill" || value === "area" ? value : "all")}
            aria-label={t("storeSharing.filter.label")}
            data-testid="store-sharing-filter"
            data-store-sharing-filter
          >
            <ToggleGroupItem value="all" data-view="all" data-kind="all" disabled={disabled}>
              {t("storeSharing.filter.all")}
            </ToggleGroupItem>
            {kinds.map((kind) => (
              <ToggleGroupItem key={kind} value={kind} data-view={kind} data-kind={kind} disabled={disabled}>
                {t(KIND_FILTER_KEY[kind])}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </StackRow>

        {/* The picker itself, with its four states. */}
        <StackRow>
          {configs.state === "loading" && (
            <div className="flex items-center gap-2.5 text-[13px] text-muted">
              <Spinner size={16} label={t("storeSharing.config.loading")} />
              {t("storeSharing.config.loading")}
            </div>
          )}

          {configs.state === "failed" && (
            <Alert variant="crit" data-testid="store-sharing-config-failed">
              <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              <AlertDescription>
                <p>{t("storeSharing.config.failed")}</p>
                <Button
                  size="xs"
                  variant="secondary"
                  className="mt-2"
                  disabled={disabled}
                  onClick={() => {
                    setConfigs({ state: "loading" });
                    void load();
                  }}
                  data-testid="store-sharing-retry"
                >
                  {t("storeSharing.config.retry")}
                </Button>
              </AlertDescription>
            </Alert>
          )}

          {configs.state === "ready" && all.length === 0 && (
            <Empty className="border-0 p-4 md:p-6" data-testid="store-sharing-empty">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <HugeiconsIcon icon={Share08Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                </EmptyMedia>
                <EmptyTitle>{t("storeSharing.config.emptyTitle")}</EmptyTitle>
                <EmptyDescription>{t("storeSharing.config.emptyBody")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          )}

          {configs.state === "ready" && all.length > 0 && configs.fallback && (
            <Alert data-testid="store-sharing-fallback">
              <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              <AlertDescription>{t("storeSharing.config.fallback")}</AlertDescription>
            </Alert>
          )}

          {configs.state === "ready" && all.length > 0 && picked === null && (
            <p className="text-[12.5px] leading-snug text-muted" data-testid="store-sharing-none-in-kind">
              {t("storeSharing.config.noneInKind", {
                kind: filter === "all" ? "" : t(KIND_FILTER_KEY[filter]),
              })}
            </p>
          )}

          {picked !== null && (
            <>
              <label htmlFor={configId} className="text-sm leading-snug text-ink">
                {t("storeSharing.config.label")}
              </label>
              <NativeSelect
                id={configId}
                value={picked.id}
                onChange={(event) => setPickedId(event.target.value)}
                disabled={disabled}
                data-testid="store-sharing-config"
              >
                {shown.map((config) => (
                  <NativeSelectOption key={config.id} value={config.id} data-kind={config.kind} data-origin={config.origin}>
                    {config.name}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
              <p className="text-[12.5px] leading-snug text-muted" data-testid="store-sharing-config-summary" data-origin={picked.origin}>
                <Badge variant="outline">{t(picked.origin === "tag" ? "storeSharing.config.origin.tag" : "storeSharing.config.origin.catalogue")}</Badge>{" "}
                {summaryFor(picked)}
              </p>
            </>
          )}
        </StackRow>

        {/* How it travels: private repository, or signed link. */}
        <StackRow>
          <p className="text-sm leading-snug text-ink">{t("storeSharing.mode.label")}</p>
          <ToggleGroup
            value={mode}
            onValueChange={(value) => setMode(value === "link" ? "link" : "git")}
            aria-label={t("storeSharing.mode.label")}
            data-testid="store-sharing-mode"
            data-store-sharing-mode
          >
            <ToggleGroupItem value="git" data-view="git" data-mode="git" disabled={disabled}>
              {t("storeSharing.mode.git")}
            </ToggleGroupItem>
            <ToggleGroupItem value="link" data-view="link" data-mode="link" disabled={disabled}>
              {t("storeSharing.mode.link")}
            </ToggleGroupItem>
          </ToggleGroup>
          <p className="text-[12.5px] leading-snug text-muted">
            {t(mode === "git" ? "storeSharing.mode.gitDetail" : "storeSharing.mode.linkDetail")}
          </p>
        </StackRow>

        {/* What that mode still needs. */}
        {mode === "git" ? (
          <StackRow>
            <label htmlFor={repoId} className="text-sm leading-snug text-ink">
              {t("storeSharing.repo.label")}
            </label>
            <MonoInput
              id={repoId}
              type="url"
              value={repoUrl}
              placeholder={t("storeSharing.repo.placeholder")}
              disabled={disabled}
              aria-invalid={repoInvalid}
              aria-describedby={`${repoId}-hint`}
              onChange={(event) => setRepoUrl(event.target.value)}
              data-testid="store-sharing-repo"
            />
            <FieldError data-testid="store-sharing-repo-error">{repoInvalid ? t("storeSharing.repo.invalid") : null}</FieldError>
            <FieldDescription id={`${repoId}-hint`}>{t("storeSharing.repo.hint")}</FieldDescription>
          </StackRow>
        ) : (
          <StackRow>
            <label htmlFor={expiryId} className="text-sm leading-snug text-ink">
              {t("storeSharing.expiry.label")}
            </label>
            <NativeSelect
              id={expiryId}
              value={expiry}
              disabled={disabled}
              onChange={(event) => {
                if (isExpiry(event.target.value)) setExpiry(event.target.value);
              }}
              data-testid="store-sharing-expiry"
            >
              <NativeSelectOption value="day">{t("storeSharing.expiry.day")}</NativeSelectOption>
              <NativeSelectOption value="week">{t("storeSharing.expiry.week")}</NativeSelectOption>
              <NativeSelectOption value="month">{t("storeSharing.expiry.month")}</NativeSelectOption>
              <NativeSelectOption value="never">{t("storeSharing.expiry.never")}</NativeSelectOption>
            </NativeSelect>
            <FieldDescription>{t("storeSharing.expiry.hint")}</FieldDescription>
          </StackRow>
        )}

        <StackRow last>
          <div className="flex flex-wrap items-center gap-2">
            <Button
              size="sm"
              disabled={!canCreate}
              onClick={() => void create()}
              data-testid="store-sharing-create"
            >
              {creating && <Spinner size={14} label={t("storeSharing.creating")} />}
              {t("storeSharing.create")}
            </Button>
          </div>
          {createError !== null && (
            <Alert variant="crit" data-testid="store-sharing-create-error">
              <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              <AlertDescription>{createError}</AlertDescription>
            </Alert>
          )}
        </StackRow>
      </Group>
      <GroupCaption>{t("storeSharing.shareCaption")}</GroupCaption>

      {/* ── What came back ─────────────────────────────────────────────── */}
      {created !== null && (
        <div className="pt-4">
          <GroupTitle>{t("storeSharing.created.title")}</GroupTitle>
          <Group data-testid="store-sharing-created" data-mode={created.mode}>
            <StackRow last>
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0">
                  <p className="flex flex-wrap items-center gap-2 text-sm text-ink">
                    {created.item.name}
                    <Badge variant="neutral">{t(MODE_KEY[created.mode])}</Badge>
                  </p>
                  <p className="mt-0.5 flex flex-wrap items-center gap-1.5 text-[12.5px] leading-snug text-muted">
                    <span>{t(created.mode === "git" ? "storeSharing.created.repo" : "storeSharing.created.link")}:</span>
                    <code className="min-w-0 break-all font-mono text-ink" data-testid="store-sharing-created-value">
                      {shareValue(created)}
                    </code>
                  </p>
                  <p className="mt-1 flex flex-wrap items-center gap-1.5 text-[12.5px] text-muted">
                    <span>{t("storeSharing.created.token")}:</span>
                    <code className="font-mono text-ink" data-testid="store-sharing-created-token">
                      {created.token}
                    </code>
                  </p>
                  <p className="mt-0.5 text-[12.5px] text-muted">
                    {created.mode === "link" &&
                      (created.expiresAt === null
                        ? t("storeSharing.created.never")
                        : t("storeSharing.created.expires", { when: formatWhen(created.expiresAt) }))}
                  </p>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <CopyValue
                    value={shareValue(created)}
                    what={
                      created.mode === "git"
                        ? t("storeSharing.row.repo", { name: repoName(created.repoUrl ?? "") })
                        : t("storeSharing.created.link")
                    }
                    disabled={disabled}
                  />
                </div>
              </div>
            </StackRow>
          </Group>
        </div>
      )}

      {/* ── A share someone handed over ────────────────────────────────── */}
      <div className="pt-4">
        <GroupTitle>{t("storeSharing.import.title")}</GroupTitle>
        <Group data-testid="store-sharing-import-card">
          <StackRow last={preview === null}>
            <label htmlFor={importId} className="text-sm leading-snug text-ink">
              {t("storeSharing.import.label")}
            </label>
            <Textarea
              id={importId}
              value={importText}
              rows={2}
              spellCheck={false}
              placeholder={t("storeSharing.import.placeholder")}
              disabled={disabled}
              aria-invalid={importError !== null}
              onChange={(event) => {
                setImportText(event.target.value);
                setImportError(null);
              }}
              data-testid="store-sharing-import"
            />
            <div className="flex flex-wrap items-center gap-2">
              <Button size="sm" variant="secondary" disabled={disabled || reading} onClick={() => void readShare()} data-testid="store-sharing-import-fetch">
                {reading ? <Spinner size={14} label={t("storeSharing.import.reading")} /> : null}
                {t("storeSharing.import.read")}
              </Button>
              {preview !== null && (
                <Button
                  size="sm"
                  variant="ghost"
                  disabled={disabled}
                  onClick={() => {
                    setPreview(null);
                    setImportError(null);
                  }}
                  data-testid="store-sharing-import-discard"
                >
                  {t("storeSharing.import.discard")}
                </Button>
              )}
            </div>
            <FieldError data-testid="store-sharing-import-error">{importError}</FieldError>
            <FieldDescription>{t("storeSharing.import.caption")}</FieldDescription>
          </StackRow>

          {preview !== null && (
            <StackRow last data-testid="store-sharing-import-preview" data-mode={preview.mode}>
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="min-w-0">
                  <p className="flex flex-wrap items-center gap-2 text-sm text-ink">
                    {preview.item.name}
                    <Badge variant="neutral">{t(MODE_KEY[preview.mode])}</Badge>
                    {preview.item.publisher !== "" && (
                      <span className="text-[12.5px] text-muted">{preview.item.publisher}</span>
                    )}
                  </p>
                  {preview.item.summary !== "" && (
                    <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{preview.item.summary}</p>
                  )}
                  <p className="mt-1 text-[12.5px] leading-snug text-muted" data-testid="store-sharing-import-value">
                    <code className="break-all font-mono text-ink">{shareValue(preview)}</code>
                  </p>
                  <p className="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-[12.5px] text-muted">
                    <span>
                      {t("storeSharing.import.mode")}: {t(MODE_KEY[preview.mode])}
                    </span>
                    {preview.signature !== null && <Badge variant="ok">{t("storeSharing.import.signature")}</Badge>}
                  </p>
                  <p className="mt-0.5 text-[12.5px] text-muted">
                    {t("storeSharing.import.created", { when: formatWhen(preview.createdAt) })}
                    {preview.mode === "link" && (
                      <>
                        {" · "}
                        {preview.expiresAt === null
                          ? t("storeSharing.row.neverExpires")
                          : t("storeSharing.import.expires", { when: formatWhen(preview.expiresAt) })}
                      </>
                    )}
                  </p>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <Button size="sm" disabled={disabled} onClick={applyShare} data-testid="store-sharing-import-apply">
                    {t("storeSharing.import.apply")}
                  </Button>
                </div>
              </div>
              <p className="text-[12.5px] leading-snug text-muted">{t("storeSharing.import.applyNote")}</p>
            </StackRow>
          )}
        </Group>
      </div>

      {/* ── Shares made or imported in this visit ──────────────────────── */}
      <div className="pt-4">
        <GroupTitle>{t("storeSharing.list.title")}</GroupTitle>
        {shares.length === 0 ? (
          <Empty className="bg-surface" data-testid="store-sharing-list-empty">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <HugeiconsIcon icon={LinkSquare02Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              </EmptyMedia>
              <EmptyTitle>{t("storeSharing.list.emptyTitle")}</EmptyTitle>
              <EmptyDescription>{t("storeSharing.list.emptyBody")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : (
          <Group data-testid="store-sharing-list">
            {shares.map((entry, index) => {
              const share = entry.share;
              return (
                <StackRow
                  key={share.token}
                  last={index === shares.length - 1}
                  data-testid="store-sharing-share"
                  data-mode={share.mode}
                  data-token={share.token}
                >
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div className="min-w-0">
                      <p className="flex flex-wrap items-center gap-2 text-sm text-ink">
                        {share.item.name}
                        <Badge variant="neutral">{t(MODE_KEY[share.mode])}</Badge>
                        <Badge variant="outline">
                          {t(entry.imported ? "storeSharing.row.imported" : "storeSharing.row.shared")}
                        </Badge>
                      </p>
                      <p className="mt-0.5 text-[12.5px] leading-snug text-muted" data-testid="store-sharing-share-value">
                        <code className="break-all font-mono text-ink">{shareValue(share)}</code>
                      </p>
                      <p className="mt-0.5 text-[12.5px] text-muted">
                        {t("storeSharing.row.created", { when: formatWhen(share.createdAt) })}
                        {share.mode === "link" && (
                          <>
                            {" · "}
                            {share.expiresAt === null
                              ? t("storeSharing.row.neverExpires")
                              : t("storeSharing.row.expires", { when: formatWhen(share.expiresAt) })}
                          </>
                        )}
                      </p>
                    </div>
                    <div className="flex shrink-0 items-center gap-1.5">
                      <CopyValue
                        value={shareValue(share)}
                        what={share.mode === "git" ? t("storeSharing.row.repo", { name: repoName(share.repoUrl ?? "") }) : t("storeSharing.created.link")}
                        disabled={disabled}
                      />
                      <Button
                        size="sm"
                        variant="ghost"
                        disabled={disabled}
                        onClick={() => revoke(share)}
                        data-testid="store-sharing-revoke"
                      >
                        {t("storeSharing.revoke")}
                      </Button>
                    </div>
                  </div>
                </StackRow>
              );
            })}
          </Group>
        )}
        <GroupCaption>
          {t("storeSharing.list.localOnly")} {t("storeSharing.list.revokeLocal")}
        </GroupCaption>
      </div>
    </PaneSection>
  );
}

function isExpiry(value: string): value is Expiry {
  return value === "day" || value === "week" || value === "month" || value === "never";
}

/** Copies one value, and says whether the browser let it. */
function CopyValue({ value, what, disabled }: { value: string; what: string; disabled: boolean }) {
  const t = useT();
  return (
    <Button
      size="icon-sm"
      variant="ghost"
      aria-label={t("storeSharing.copy", { what })}
      title={t("storeSharing.copy", { what })}
      disabled={disabled}
      onClick={() => {
        void navigator.clipboard?.writeText(value).then(
          () => toast.done(t("storeSharing.copied")),
          () => toast.error(t("storeSharing.copyFailed"), undefined, { help: "apps" }),
        );
      }}
      data-testid="store-sharing-copy"
    >
      <HugeiconsIcon icon={Copy01Icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );
}
