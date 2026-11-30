/* Store: Skills section (user scope).
 *
 * A searchable catalogue of skill repositories and the skills they hold.
 * A skill is prose an assistant carries: instructions it reads, never a tool
 * it runs. Installing one adds that prose to a chosen assistant; any tool
 * exposure is a later, separate concern.
 *
 * Data comes from listStoreSkills() and the shared fixture transport. The
 * foundation's fixtures.ts is owned by another module, so this section
 * registers its catalogue into the fixture catalogue at load time instead of
 * editing that file: the transport then lists, installs and removes these
 * entries exactly as it does its own. Custom repositories are registered the
 * same way when they are added.
 *
 * Nothing user-facing names a container runtime, an orchestrator or any of
 * their nouns.
 */

import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { Alert01Icon } from "@hugeicons/core-free-icons";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Input, MonoInput } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/spinner";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { toast } from "@/components/ui/toast";
import { getTag, type TagAssistant } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { Group, GroupCaption, GroupTitle, PaneSection, StackRow } from "@/screens/settings/rows";
import { installStoreItem, listStoreInstalled, listStoreSkills, removeStoreInstalled } from "./api";
import { FIXTURE_CATALOGUE } from "./fixtures";
import { STORE_SKILLS_SECTION } from "./sections";
import type { StoreInstalled, StoreItem, StoreSectionProps } from "./types";

// ── Categories ─────────────────────────────────────────────────────────────

type SkillCategory = "engineering" | "writing" | "research" | "productivity" | "design" | "operations";

const SKILL_CATEGORY_OPTIONS: readonly { value: string; labelKey: MessageKey }[] = [
  { value: "all", labelKey: "storeSkills.category.all" },
  { value: "engineering", labelKey: "storeSkills.category.engineering" },
  { value: "writing", labelKey: "storeSkills.category.writing" },
  { value: "research", labelKey: "storeSkills.category.research" },
  { value: "productivity", labelKey: "storeSkills.category.productivity" },
  { value: "design", labelKey: "storeSkills.category.design" },
  { value: "operations", labelKey: "storeSkills.category.operations" },
];

const CATEGORY_KEYS: Record<SkillCategory, MessageKey> = {
  engineering: "storeSkills.category.engineering",
  writing: "storeSkills.category.writing",
  research: "storeSkills.category.research",
  productivity: "storeSkills.category.productivity",
  design: "storeSkills.category.design",
  operations: "storeSkills.category.operations",
};

function categoryKey(category: string | undefined): MessageKey | null {
  if (category === undefined) return null;
  return category in CATEGORY_KEYS ? CATEGORY_KEYS[category as SkillCategory] : null;
}

// ── Default repositories (fixture data for the skills catalogue) ───────────
//
// These are the repositories the catalogue opens with. Anthropic's document
// format skills (docx, pdf, pptx, xlsx) are deliberately absent: they package
// document converters, not prose an assistant carries. Anything LosOS already
// ships is absent too, so the list never offers a second copy of a built-in.

interface SkillDefinition {
  name: string;
  summary: string;
  category: SkillCategory;
  /** Folder inside the repository; defaults to the skill's name. */
  path?: string;
}

interface SkillRepoFixture {
  source: string;
  publisher: string;
  verified?: boolean;
  /** Folder the skills live under; each skill's path is appended. */
  subpath?: string;
  ref?: string;
  skills: readonly SkillDefinition[];
}

const DEFAULT_SKILL_REPOS: readonly SkillRepoFixture[] = [
  {
    source: "backnotprop/pstack",
    publisher: "backnotprop",
    verified: true,
    subpath: "skills",
    ref: "main",
    skills: [
      {
        name: "brainstorming",
        summary: "Turn a rough idea into a plan before writing code.",
        category: "engineering",
      },
      {
        name: "code-review",
        summary: "Review a change against the repository's standards and the original request.",
        category: "engineering",
      },
      {
        name: "debugging",
        summary: "Find the cause of a failure before proposing a fix.",
        category: "engineering",
      },
      {
        name: "planning",
        summary: "Break a feature into ordered, testable steps.",
        category: "productivity",
      },
    ],
  },
  {
    source: "mattpocock/skills",
    publisher: "mattpocock",
    verified: true,
    ref: "main",
    skills: [
      {
        name: "typescript-best-practices",
        summary: "Keep TypeScript types honest without turning the codebase into type puzzles.",
        category: "engineering",
      },
      {
        name: "ts-error-decoder",
        summary: "Read a long TypeScript error and fix the cause rather than the message.",
        category: "engineering",
      },
      {
        name: "migrate-to-shoehorn",
        summary: "Replace type assertions in tests with partial test data.",
        category: "engineering",
      },
    ],
  },
  {
    source: "anthropics/skills",
    publisher: "Anthropic",
    verified: true,
    ref: "main",
    skills: [
      {
        name: "brand-guidelines",
        summary: "Apply a brand's colours and typography to a document or page.",
        category: "design",
      },
      {
        name: "canvas-design",
        summary: "Design a poster or a page with a clear visual system.",
        category: "design",
      },
      {
        name: "internal-comms",
        summary: "Write status updates, FAQs and incident notes in a company's voice.",
        category: "writing",
      },
      {
        name: "mcp-builder",
        summary: "Build a small server with well-shaped, documented tools.",
        category: "engineering",
      },
      {
        name: "webapp-testing",
        summary: "Drive a local web app and check what it actually does.",
        category: "engineering",
      },
      {
        name: "skill-creator",
        summary: "Write a new skill with a clear trigger and a tight workflow.",
        category: "writing",
      },
    ],
  },
  {
    source: "openai/plugins",
    publisher: "OpenAI",
    verified: true,
    ref: "main",
    skills: [
      {
        name: "openai-docs",
        summary: "Answer questions about OpenAI products from official documentation.",
        category: "research",
      },
      {
        name: "chatgpt-apps",
        summary: "Build an app that combines a server with a small widget interface.",
        category: "engineering",
      },
      {
        name: "speech",
        summary: "Turn text into narration with the OpenAI Audio API.",
        category: "writing",
      },
      {
        name: "transcribe",
        summary: "Transcribe a recording, with speakers labelled when asked.",
        category: "productivity",
      },
    ],
  },
  {
    source: "openai/skills",
    publisher: "OpenAI",
    verified: true,
    subpath: "skills/.curated",
    ref: "main",
    skills: [
      {
        name: "jupyter-notebook",
        summary: "Scaffold and edit a notebook for an experiment or a tutorial.",
        category: "engineering",
      },
      {
        name: "linear",
        summary: "Read and update issues, projects and team workflows in Linear.",
        category: "productivity",
      },
      {
        name: "sentry",
        summary: "Inspect recent production errors and the context around them.",
        category: "operations",
      },
      {
        name: "cloudflare-deploy",
        summary: "Deploy a Worker or Pages project to Cloudflare.",
        category: "operations",
      },
    ],
  },
  {
    source: "dasmatus/dots",
    publisher: "dasmatus",
    verified: false,
    subpath: "skills",
    ref: "main",
    skills: [
      {
        name: "nix-flake",
        summary: "Add a toolchain to a flake and keep the lock file honest.",
        category: "operations",
      },
      {
        name: "dotfiles-bootstrap",
        summary: "Set up a new machine from a dotfiles repository.",
        category: "operations",
      },
      {
        name: "shell-audit",
        summary: "Review shell startup files for slow or surprising commands.",
        category: "operations",
      },
    ],
  },
];

const KNOWN_SUBPATHS: Record<string, string> = {
  "backnotprop/pstack": "skills",
  "openai/skills": "skills/.curated",
  "dasmatus/dots": "skills",
};

const DEFAULT_SOURCE_ORDER: readonly string[] = DEFAULT_SKILL_REPOS.map((repo) => repo.source);

// ── Turning repositories into catalogue entries ────────────────────────────

function slug(value: string): string {
  return value
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}

function repoInstallRef(
  source: string,
  subpath: string | undefined,
  ref: string | undefined,
  path: string | undefined,
): string {
  const parts = [subpath, path].filter((part): part is string => part !== undefined && part !== "");
  const suffix = parts.length > 0 ? `/${parts.join("/")}` : "";
  const revision = ref !== undefined && ref !== "" ? `#${ref}` : "";
  return `git+https://github.com/${source}${suffix}${revision}`;
}

function itemsForRepo(repo: SkillRepoFixture): StoreItem[] {
  return repo.skills.map((skill) => ({
    id: `skill-${slug(repo.source)}-${slug(skill.path ?? skill.name)}`,
    kind: "skill",
    name: skill.name,
    summary: skill.summary,
    source: repo.source,
    publisher: repo.publisher,
    ...(repo.verified === true ? { verified: true } : {}),
    category: skill.category,
    installRef: repoInstallRef(repo.source, repo.subpath, repo.ref, skill.path ?? skill.name),
  }));
}

/* The shared fixture transport resolves installs through FIXTURE_CATALOGUE
 * in fixtures.ts. That file belongs to the foundation and stays untouched,
 * so the skills catalogue registers itself into the same array here. */
function registerItems(items: readonly StoreItem[]): void {
  const catalogue = FIXTURE_CATALOGUE as StoreItem[];
  for (const item of items) {
    if (!catalogue.some((existing) => existing.id === item.id)) catalogue.push(item);
  }
}

registerItems(DEFAULT_SKILL_REPOS.flatMap(itemsForRepo));

// ── Custom repository parsing ──────────────────────────────────────────────

interface CustomRepo {
  source: string;
  publisher: string;
  subpath?: string;
  ref?: string;
}

type ParsedRepo =
  | { ok: true; owner: string; repo: string; source: string; subpath?: string; ref?: string }
  | { ok: false; errorKey: MessageKey };

const SEGMENT = /^[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?$/;
const PATH_SEGMENT = /^[A-Za-z0-9._-]+$/;
const REF = /^[A-Za-z0-9][A-Za-z0-9._/-]*$/;

function parseRepoInput(raw: string): ParsedRepo {
  const input = raw.trim();
  if (input === "") return { ok: false, errorKey: "storeSkills.custom.error.empty" };

  let body = input;
  let ref: string | undefined;
  const hash = body.indexOf("#");
  if (hash >= 0) {
    ref = body.slice(hash + 1).trim();
    body = body.slice(0, hash).trim();
    if (ref === "" || ref.includes("..") || !REF.test(ref)) {
      return { ok: false, errorKey: "storeSkills.custom.error.ref" };
    }
  }

  const parts = body.split("/");
  if (parts.length < 2) return { ok: false, errorKey: "storeSkills.custom.error.format" };

  const owner = parts[0];
  const repo = parts[1];
  if (owner === undefined || !SEGMENT.test(owner)) {
    return { ok: false, errorKey: "storeSkills.custom.error.owner" };
  }
  if (repo === undefined || !SEGMENT.test(repo)) {
    return { ok: false, errorKey: "storeSkills.custom.error.repo" };
  }

  const rest = parts.slice(2);
  if (rest.some((part) => part === "" || part === "." || part === ".." || !PATH_SEGMENT.test(part))) {
    return { ok: false, errorKey: "storeSkills.custom.error.path" };
  }

  const subpath = rest.length > 0 ? rest.join("/") : undefined;
  return {
    ok: true,
    owner,
    repo,
    source: `${owner}/${repo}`,
    ...(subpath !== undefined ? { subpath } : {}),
    ...(ref !== undefined ? { ref } : {}),
  };
}

// ── Grouping and filtering ─────────────────────────────────────────────────

interface RepoGroup {
  source: string;
  publisher: string;
  verified: boolean;
  custom: boolean;
  items: StoreItem[];
}

function groupBySource(items: readonly StoreItem[], customSources: ReadonlySet<string>): RepoGroup[] {
  const groups = new Map<string, RepoGroup>();
  for (const item of items) {
    const existing = groups.get(item.source);
    if (existing === undefined) {
      groups.set(item.source, {
        source: item.source,
        publisher: item.publisher,
        verified: item.verified === true,
        custom: customSources.has(item.source),
        items: [item],
      });
    } else {
      existing.items.push(item);
      existing.verified ||= item.verified === true;
    }
  }
  return [...groups.values()];
}

function sortGroups(groups: RepoGroup[]): RepoGroup[] {
  return [...groups].sort((a, b) => {
    const ai = DEFAULT_SOURCE_ORDER.indexOf(a.source);
    const bi = DEFAULT_SOURCE_ORDER.indexOf(b.source);
    if (ai !== -1 || bi !== -1) {
      return (ai === -1 ? DEFAULT_SOURCE_ORDER.length : ai) - (bi === -1 ? DEFAULT_SOURCE_ORDER.length : bi);
    }
    if (a.custom !== b.custom) return a.custom ? 1 : -1;
    return a.source.localeCompare(b.source);
  });
}

function matchesQuery(item: StoreItem, query: string): boolean {
  if (query === "") return true;
  return [item.name, item.summary, item.source, item.publisher, item.category ?? ""]
    .join(" ")
    .toLowerCase()
    .includes(query);
}

// ── Section states ─────────────────────────────────────────────────────────

type CatalogueState =
  | { kind: "loading" }
  | { kind: "failed" }
  | { kind: "ready"; items: StoreItem[] };

type InstalledState =
  | { kind: "loading" }
  | { kind: "failed" }
  | { kind: "ready"; items: StoreInstalled[] };

// ── The section ────────────────────────────────────────────────────────────

export function StoreSkillsSection({ active, disabled }: StoreSectionProps) {
  const t = useT();
  const searchId = React.useId();
  const assistantId = React.useId();
  const customId = React.useId();
  const customHintId = React.useId();
  const customErrorId = React.useId();

  const [catalogue, setCatalogue] = React.useState<CatalogueState>({ kind: "loading" });
  const [installed, setInstalled] = React.useState<InstalledState>({ kind: "loading" });
  const [assistants, setAssistants] = React.useState<readonly TagAssistant[]>([]);
  const [assistantSlug, setAssistantSlug] = React.useState("loso");
  const [category, setCategory] = React.useState("all");
  const [query, setQuery] = React.useState("");
  const [selected, setSelected] = React.useState<ReadonlySet<string>>(() => new Set());
  const [customRepos, setCustomRepos] = React.useState<readonly CustomRepo[]>([]);
  const [customInput, setCustomInput] = React.useState("");
  const [customError, setCustomError] = React.useState<MessageKey | null>(null);
  const [installing, setInstalling] = React.useState(false);
  const [removingId, setRemovingId] = React.useState<string | null>(null);

  const loadCatalogue = React.useCallback(async (): Promise<void> => {
    setCatalogue({ kind: "loading" });
    try {
      const list = await listStoreSkills();
      if (!Array.isArray(list.items)) throw new Error("no list");
      setCatalogue({ kind: "ready", items: list.items });
    } catch {
      setCatalogue({ kind: "failed" });
    }
  }, []);

  const loadInstalled = React.useCallback(async (): Promise<void> => {
    setInstalled({ kind: "loading" });
    try {
      const list = await listStoreInstalled();
      if (!Array.isArray(list.items)) throw new Error("no list");
      setInstalled({ kind: "ready", items: list.items.filter((item) => item.kind === "skill") });
    } catch {
      setInstalled({ kind: "failed" });
    }
  }, []);

  React.useEffect(() => {
    if (!active) return;
    void loadCatalogue();
    void loadInstalled();
  }, [active, loadCatalogue, loadInstalled]);

  React.useEffect(() => {
    if (!active) return;
    let live = true;
    getTag()
      .then((view) => {
        if (!live) return;
        const list = Array.isArray(view.assistants) ? view.assistants.filter((assistant) => assistant.enabled) : [];
        setAssistants(list);
        if (list.length > 0) {
          setAssistantSlug((current) => {
            if (list.some((assistant) => assistant.slug === current)) return current;
            return list[0]?.slug ?? current;
          });
        }
      })
      .catch(() => {
        if (live) setAssistants([]);
      });
    return () => {
      live = false;
    };
  }, [active]);

  const customSources = React.useMemo(
    () => new Set(customRepos.map((repo) => repo.source)),
    [customRepos],
  );

  const groups = React.useMemo(() => {
    if (catalogue.kind !== "ready") return [];
    const normalized = query.trim().toLowerCase();
    const filtered = catalogue.items.filter((item) => {
      if (category !== "all" && item.category !== category) return false;
      return matchesQuery(item, normalized);
    });
    return sortGroups(groupBySource(filtered, customSources));
  }, [catalogue, category, query, customSources]);

  const toggleSkill = (id: string, checked: boolean): void => {
    setSelected((current) => {
      const next = new Set(current);
      if (checked) next.add(id);
      else next.delete(id);
      return next;
    });
  };

  const addRepo = async (event: React.FormEvent<HTMLFormElement>): Promise<void> => {
    event.preventDefault();
    const parsed = parseRepoInput(customInput);
    if (!parsed.ok) {
      setCustomError(parsed.errorKey);
      return;
    }

    const known =
      catalogue.kind === "ready" &&
      catalogue.items.some((item) => item.source.toLowerCase() === parsed.source.toLowerCase());
    if (known) {
      setCustomError("storeSkills.custom.duplicate");
      return;
    }

    const repo: CustomRepo = {
      source: parsed.source,
      publisher: parsed.owner,
      ...(parsed.subpath !== undefined ? { subpath: parsed.subpath } : {}),
      ...(parsed.ref !== undefined ? { ref: parsed.ref } : {}),
    };
    const segments = parsed.subpath?.split("/").filter((part) => part !== "") ?? [];
    const leaf = segments.length > 0 ? segments[segments.length - 1] : undefined;
    const name = leaf !== undefined && leaf !== "" && !leaf.startsWith(".") ? leaf : parsed.repo;
    const location = parsed.subpath !== undefined ? `${parsed.source}/${parsed.subpath}` : parsed.source;
    const item: StoreItem = {
      id: `skill-custom-${slug(parsed.source)}-${slug(name)}`,
      kind: "skill",
      name,
      summary: t("storeSkills.custom.skillSummary", { source: location }),
      source: parsed.source,
      publisher: parsed.owner,
      category: "engineering",
      installRef: repoInstallRef(parsed.source, parsed.subpath, parsed.ref, ""),
    };

    registerItems([item]);
    setCustomRepos((current) => [...current, repo]);
    setCustomInput("");
    setCustomError(null);
    toast.success(t("storeSkills.custom.added", { source: parsed.source }));
    await loadCatalogue();
  };

  const installSelected = async (): Promise<void> => {
    const assistant = assistantSlug.trim();
    if (selected.size === 0) {
      toast.error(t("storeSkills.install.none"), undefined, { help: "apps" });
      return;
    }
    if (assistant === "") {
      toast.error(t("storeSkills.install.needAssistant"), undefined, { help: "apps" });
      return;
    }
    if (catalogue.kind !== "ready") return;

    const items = catalogue.items.filter((item) => selected.has(item.id));
    if (items.length === 0) return;

    setInstalling(true);
    try {
      for (const item of items) {
        await installStoreItem({ itemId: item.id, target: "assistant", assistantSlug: assistant });
      }
      toast.success(t("storeSkills.install.success", { count: items.length, assistant }));
      setSelected(new Set());
      await loadInstalled();
    } catch (error) {
      toast.error(t("storeSkills.install.failed"), error instanceof Error ? error.message : undefined, {
        help: "apps",
      });
    } finally {
      setInstalling(false);
    }
  };

  const removeInstalled = async (record: StoreInstalled): Promise<void> => {
    setRemovingId(record.id);
    try {
      await removeStoreInstalled(record.id);
      toast.success(t("storeSkills.installed.removed", { name: record.name }));
      await loadInstalled();
    } catch (error) {
      toast.error(
        t("storeSkills.installed.removeFailed", { name: record.name }),
        error instanceof Error ? error.message : undefined,
        { help: "apps" },
      );
    } finally {
      setRemovingId(null);
    }
  };

  const subpathFor = (source: string): string | undefined =>
    customRepos.find((repo) => repo.source === source)?.subpath ?? KNOWN_SUBPATHS[source];

  const selectedCount = t("storeSkills.selected", { count: selected.size });
  const resultCount =
    catalogue.kind === "ready"
      ? t("storeSkills.repo.count", {
          count: groups.reduce((sum, group) => sum + group.items.length, 0),
        })
      : null;

  return (
    <PaneSection data-testid={STORE_SKILLS_SECTION.testId} data-scope={STORE_SKILLS_SECTION.scope}>
      <div className="flex flex-wrap items-center gap-2 pb-1.5">
        <GroupTitle className="pb-0">{t("storeSkills.title")}</GroupTitle>
        <Badge variant="neutral">{t("store.scope.user")}</Badge>
      </div>
      <p className="mb-3 max-w-prose text-[12.5px] leading-snug text-muted">{t("storeSkills.intro")}</p>

      <Group>
        <StackRow>
          <label htmlFor={searchId} className="sr-only">
            {t("storeSkills.search.label")}
          </label>
          <Input
            id={searchId}
            type="search"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            placeholder={t("storeSkills.search.placeholder")}
            disabled={disabled}
            data-testid="skill-search"
          />
        </StackRow>
        <StackRow last>
          <div className="flex flex-wrap items-center justify-between gap-2">
            <ToggleGroup
              value={category}
              onValueChange={setCategory}
              aria-label={t("storeSkills.category.label")}
              data-testid="skill-category-filter"
              data-store-skills-filter
              variant="outline"
              size="sm"
            >
              {SKILL_CATEGORY_OPTIONS.map((option) => (
                <ToggleGroupItem
                  key={option.value}
                  value={option.value}
                  disabled={disabled}
                  data-view={option.value}
                  data-category={option.value}
                >
                  {t(option.labelKey)}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
            {resultCount !== null && (
              <span className="text-[12.5px] text-muted" data-testid="skill-result-count">
                {resultCount}
              </span>
            )}
          </div>
        </StackRow>
      </Group>

      <Group className="mt-4">
        <StackRow last>
          <div className="flex flex-wrap items-end justify-between gap-3">
            <div className="min-w-0">
              <p className="text-sm font-medium leading-snug text-ink">{t("storeSkills.install.title")}</p>
              <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{t("storeSkills.install.hint")}</p>
              <p className="mt-1 text-[12.5px] leading-snug text-muted" data-testid="skill-selected-count">
                {selectedCount}
              </p>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <label htmlFor={assistantId} className="sr-only">
                {t("storeSkills.assistant.label")}
              </label>
              {assistants.length > 0 ? (
                <NativeSelect
                  id={assistantId}
                  value={assistantSlug}
                  onChange={(event) => setAssistantSlug(event.target.value)}
                  disabled={disabled || installing}
                  data-testid="skill-assistant-select"
                >
                  {assistants.map((assistant) => (
                    <NativeSelectOption key={assistant.slug} value={assistant.slug}>
                      {assistant.display}
                    </NativeSelectOption>
                  ))}
                </NativeSelect>
              ) : (
                <MonoInput
                  id={assistantId}
                  value={assistantSlug}
                  onChange={(event) => setAssistantSlug(event.target.value)}
                  placeholder={t("storeSkills.assistant.placeholder")}
                  disabled={disabled || installing}
                  data-testid="skill-assistant-input"
                  className="w-40"
                />
              )}
              <Button
                size="sm"
                disabled={
                  disabled ||
                  installing ||
                  catalogue.kind !== "ready" ||
                  selected.size === 0 ||
                  assistantSlug.trim() === ""
                }
                onClick={() => void installSelected()}
                data-testid="skill-install"
              >
                {installing && <Spinner size={14} label={t("storeSkills.install.installing")} />}
                {installing ? t("storeSkills.install.installing") : t("storeSkills.install.button")}
              </Button>
            </div>
          </div>
        </StackRow>
      </Group>

      {catalogue.kind === "loading" && (
        <Group className="mt-4" data-testid="skill-loading">
          <StackRow last>
            <Spinner label={t("storeSkills.loading")} className="text-muted" />
          </StackRow>
        </Group>
      )}

      {catalogue.kind === "failed" && (
        <Group className="mt-4" data-testid="skill-failed">
          <StackRow last>
            <Alert variant="crit">
              <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              <AlertDescription>
                <p>{t("storeSkills.failed")}</p>
                <Button
                  size="xs"
                  variant="secondary"
                  className="mt-2"
                  disabled={disabled}
                  onClick={() => void loadCatalogue()}
                  data-testid="skill-retry"
                >
                  {t("storeSkills.retry")}
                </Button>
              </AlertDescription>
            </Alert>
          </StackRow>
        </Group>
      )}

      {catalogue.kind === "ready" && catalogue.items.length === 0 && (
        <Empty className="mt-4 bg-surface" data-testid="skill-empty">
          <EmptyHeader>
            <EmptyTitle>{t("storeSkills.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("storeSkills.emptyCatalogue")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}

      {catalogue.kind === "ready" && catalogue.items.length > 0 && groups.length === 0 && (
        <Empty className="mt-4 bg-surface" data-testid="skill-empty">
          <EmptyHeader>
            <EmptyTitle>{t("storeSkills.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("storeSkills.empty")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}

      {catalogue.kind === "ready" && groups.length > 0 && (
        <div className="mt-4 flex flex-col gap-4" data-testid="skill-repos">
          {groups.map((group) => (
            <RepoCard
              key={group.source}
              group={group}
              subpath={subpathFor(group.source)}
              selected={selected}
              disabled={disabled}
              onToggle={toggleSkill}
            />
          ))}
        </div>
      )}

      <div className="mt-6">
        <GroupTitle>{t("storeSkills.custom.title")}</GroupTitle>
        <Group>
          <StackRow last>
            <form onSubmit={(event) => void addRepo(event)} className="flex flex-col gap-2">
              <label htmlFor={customId} className="text-sm font-medium leading-snug text-ink">
                {t("storeSkills.custom.label")}
              </label>
              <div className="flex flex-wrap items-start gap-2">
                <MonoInput
                  id={customId}
                  value={customInput}
                  onChange={(event) => {
                    setCustomInput(event.target.value);
                    if (customError !== null) setCustomError(null);
                  }}
                  placeholder={t("storeSkills.custom.placeholder")}
                  disabled={disabled}
                  aria-invalid={customError !== null}
                  aria-describedby={customError !== null ? `${customHintId} ${customErrorId}` : customHintId}
                  data-testid="skill-repo-input"
                  className="min-w-0 flex-1"
                />
                <Button
                  type="submit"
                  size="sm"
                  disabled={disabled || customInput.trim() === ""}
                  data-testid="skill-repo-add"
                >
                  {t("storeSkills.custom.add")}
                </Button>
              </div>
              {customError !== null && (
                <p
                  id={customErrorId}
                  className="text-[12.5px] leading-snug text-crit"
                  data-testid="skill-repo-error"
                >
                  {t(customError)}
                </p>
              )}
              <p id={customHintId} className="text-[12.5px] leading-snug text-muted">
                {t("storeSkills.custom.hint")}
              </p>
            </form>
          </StackRow>
        </Group>
      </div>

      <div className="mt-6">
        <div className="flex items-end justify-between gap-3 pb-1.5">
          <GroupTitle className="pb-0">{t("storeSkills.installed.title")}</GroupTitle>
        </div>

        {installed.kind === "loading" && (
          <Group data-testid="skill-installed-loading">
            <StackRow last>
              <Spinner label={t("storeSkills.installed.loading")} className="text-muted" />
            </StackRow>
          </Group>
        )}

        {installed.kind === "failed" && (
          <Group data-testid="skill-installed-failed">
            <StackRow last>
              <Alert variant="crit">
                <HugeiconsIcon icon={Alert01Icon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                <AlertDescription>
                  <p>{t("storeSkills.installed.failed")}</p>
                  <Button
                    size="xs"
                    variant="secondary"
                    className="mt-2"
                    disabled={disabled}
                    onClick={() => void loadInstalled()}
                    data-testid="skill-installed-retry"
                  >
                    {t("storeSkills.retry")}
                  </Button>
                </AlertDescription>
              </Alert>
            </StackRow>
          </Group>
        )}

        {installed.kind === "ready" && installed.items.length === 0 && (
          <Group>
            <StackRow last>
              <p className="text-[12.5px] leading-snug text-muted" data-testid="skill-installed-empty">
                {t("storeSkills.installed.empty")}
              </p>
            </StackRow>
          </Group>
        )}

        {installed.kind === "ready" && installed.items.length > 0 && (
          <Group data-testid="skill-installed">
            {installed.items.map((record, index) => (
              <StackRow
                key={record.id}
                last={index === installed.items.length - 1}
                data-testid="skill-installed-item"
                data-skill-name={record.name}
                data-installed-id={record.id}
              >
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div className="min-w-0">
                    <p className="text-sm font-medium leading-snug text-ink">{record.name}</p>
                    <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{record.source}</p>
                    {record.assistantSlug !== undefined && (
                      <p className="mt-0.5 text-[12.5px] leading-snug text-muted">
                        {t("storeSkills.installed.forAssistant", { assistant: record.assistantSlug })}
                      </p>
                    )}
                  </div>
                  <Button
                    size="xs"
                    variant="ghost"
                    disabled={disabled || removingId === record.id}
                    onClick={() => void removeInstalled(record)}
                    data-testid="skill-remove"
                  >
                    {removingId === record.id
                      ? t("storeSkills.installed.removing")
                      : t("storeSkills.installed.remove")}
                  </Button>
                </div>
              </StackRow>
            ))}
          </Group>
        )}

        {installed.kind === "ready" && <GroupCaption>{t("storeSkills.installed.caption")}</GroupCaption>}
      </div>

      <p className="mt-4 max-w-prose text-[12.5px] leading-snug text-muted">{t("storeSkills.notTool")}</p>
    </PaneSection>
  );
}

// ── Rows ───────────────────────────────────────────────────────────────────

function RepoCard({
  group,
  subpath,
  selected,
  disabled,
  onToggle,
}: {
  group: RepoGroup;
  subpath: string | undefined;
  selected: ReadonlySet<string>;
  disabled: boolean;
  onToggle: (id: string, checked: boolean) => void;
}) {
  const t = useT();
  return (
    <Group
      data-testid={`skill-repo-${slug(group.source)}`}
      data-repo={group.source}
      data-source={group.source}
      data-custom={group.custom ? "true" : undefined}
      data-subpath={subpath}
    >
      <StackRow>
        <div className="flex flex-wrap items-start justify-between gap-2">
          <div className="min-w-0">
            <p className="text-sm font-medium leading-snug text-ink">{group.source}</p>
            <p className="text-[12.5px] leading-snug text-muted">
              {group.publisher}
              {subpath !== undefined && <span className="ml-1.5 font-mono text-[12px]">{subpath}</span>}
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-1.5">
            {group.verified && <Badge variant="ok">{t("storeSkills.repo.verified")}</Badge>}
            {group.custom && <Badge variant="outline">{t("storeSkills.repo.custom")}</Badge>}
            <Badge variant="neutral">{t("storeSkills.repo.count", { count: group.items.length })}</Badge>
          </div>
        </div>
      </StackRow>
      {group.items.map((item, index) => (
        <SkillRow
          key={item.id}
          item={item}
          selected={selected.has(item.id)}
          disabled={disabled}
          onToggle={onToggle}
          last={index === group.items.length - 1}
        />
      ))}
    </Group>
  );
}

function SkillRow({
  item,
  selected,
  disabled,
  onToggle,
  last,
}: {
  item: StoreItem;
  selected: boolean;
  disabled: boolean;
  onToggle: (id: string, checked: boolean) => void;
  last: boolean;
}) {
  const t = useT();
  const id = React.useId();
  const category = categoryKey(item.category);
  return (
    <StackRow
      last={last}
      data-testid="skill-item"
      data-skill-id={item.id}
      data-skill-name={item.name}
      data-category={item.category ?? ""}
      data-source={item.source}
      data-selected={selected ? "true" : undefined}
    >
      <div className="flex items-start gap-3">
        <input
          id={id}
          type="checkbox"
          checked={selected}
          disabled={disabled}
          onChange={(event) => onToggle(item.id, event.target.checked)}
          className="mt-0.5 size-4 shrink-0 accent-accent"
        />
        <div className="min-w-0 flex-1">
          <label
            htmlFor={id}
            className="flex flex-wrap items-center gap-2 text-sm font-medium leading-snug text-ink"
          >
            {item.name}
            {category !== null && <Badge variant="neutral">{t(category)}</Badge>}
          </label>
          <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{item.summary}</p>
        </div>
      </div>
    </StackRow>
  );
}
