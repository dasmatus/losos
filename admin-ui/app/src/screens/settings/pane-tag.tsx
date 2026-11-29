import * as React from "react";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import {
  BoltIcon,
  BookOpen01Icon,
  BotIcon,
  BrainIcon,
  Cancel01Icon,
  HeartIcon,
  Leaf01Icon,
  MoonIcon,
  PencilEdit02Icon,
  PlusSignIcon,
  Robot01Icon,
  Shield01Icon,
  SparklesIcon,
  StarIcon,
  Sun01Icon,
} from "@hugeicons/core-free-icons";
import {
  ApiError,
  canUse,
  DEFAULT_TAG_BOT_COLOR,
  DEFAULT_TAG_BOT_ICON,
  deleteTagSkill,
  getTag,
  putTagAssistant,
  putTagClearance,
  putTagSkill,
  TAG_BOT_COLORS,
  TAG_BOT_ICONS,
  type TagAssistant,
  type TagBotColor,
  type TagBotIcon,
  type TagSkill,
  type TagView,
  type Visibility,
} from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { Badge } from "@/components/ui/badge";
import { VisibilityBadge, VisibilityField } from "@/components/visibility";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/progress";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { toast } from "@/components/ui/toast";
import { unslothModelsByTps, DEFAULT_UNSLOTH_MODEL } from "@/chat/unsloth-models";
import { cn } from "@/lib/utils";
import { Group, GroupCaption, GroupTitle, PaneSection, Row, RowText, RowValue, StackRow } from "./rows";

/* LosOS Tag (backend/src/tag.rs): the bots people tag in LosOS Chat and the
 * visibility at which each may read. Visibility is Git's three-word scale —
 * private, internal, public — shared through components/visibility.tsx, never
 * a free-text level. The pane is a list of bots; one compact dialog makes a
 * new bot or edits an existing one. Skills and asks stay where they were. */

type Loading = { kind: "loading" } | { kind: "ready"; view: TagView } | { kind: "failed"; message: string };

/** One icon per mascot in backend's `BOT_ICONS`, in the same order. */
const ICONS: Record<TagBotIcon, IconSvgElement> = {
  star: StarIcon,
  sparkles: SparklesIcon,
  bot: BotIcon,
  brain: BrainIcon,
  robot: Robot01Icon,
  heart: HeartIcon,
  leaf: Leaf01Icon,
  sun: Sun01Icon,
  moon: MoonIcon,
  bolt: BoltIcon,
  book: BookOpen01Icon,
  shield: Shield01Icon,
};

/** Swatches mirror `BOT_COLORS` in backend/src/tag.rs. Static classes so the
 *  CSP's style-src never has to allow an inline style attribute. */
const COLOR_BG: Record<TagBotColor, string> = {
  black: "bg-[#262b31]",
  brown: "bg-[#8a5a3b]",
  red: "bg-[#b8443f]",
  orange: "bg-[#d4772c]",
  amber: "bg-[#c69a24]",
  green: "bg-[#2e7357]",
  teal: "bg-[#0e6e7d]",
  blue: "bg-[#2f5f9e]",
  purple: "bg-[#6a4c9c]",
  pink: "bg-[#c05f86]",
  grey: "bg-[#7b8793]",
};

/** Git's three labels are reused as they are; only the explanation is
 *  adapted from Git's push/clone to what a reader does. */
const TAG_VISIBILITY_HINTS: Record<Visibility, MessageKey> = {
  private: "tag.visibility.privateHint",
  internal: "tag.visibility.internalHint",
  public: "tag.visibility.publicHint",
};

function colorOf(value: string | undefined): TagBotColor {
  return TAG_BOT_COLORS.find((color) => color === value) ?? DEFAULT_TAG_BOT_COLOR;
}

function iconOf(value: string | undefined): TagBotIcon {
  return TAG_BOT_ICONS.find((icon) => icon === value) ?? DEFAULT_TAG_BOT_ICON;
}

/** A bot's mascot on its colour, as a compact avatar. */
function BotAvatar({ bot, className }: { bot: TagAssistant; className?: string }) {
  const color = colorOf(bot.color);
  const icon = iconOf(bot.icon);
  return (
    <span
      className={cn("inline-grid size-9 shrink-0 place-items-center rounded-full text-white", COLOR_BG[color], className)}
      data-bot-color={color}
      data-bot-icon={icon}
      aria-hidden="true"
    >
      <HugeiconsIcon icon={ICONS[icon]} size={18} strokeWidth={1.8} color="currentColor" />
    </span>
  );
}

export function TagPane({ locked }: { locked: boolean }) {
  const t = useT();
  const [state, setState] = React.useState<Loading>({ kind: "loading" });
  const [reload, setReload] = React.useState(0);

  React.useEffect(() => {
    let live = true;
    setState({ kind: "loading" });
    getTag()
      .then((view) => {
        if (live) setState({ kind: "ready", view });
      })
      .catch((error: unknown) => {
        if (live) {
          setState({
            kind: "failed",
            message: error instanceof ApiError ? error.message : String(error),
          });
        }
      });
    return () => {
      live = false;
    };
  }, [reload]);

  if (state.kind === "loading" || state.kind === "failed") {
    return (
      <PaneSection>
        <Group>
          <Row last>
            <RowText title={state.kind === "loading" ? t("tag.loading") : t("tag.failed")} detail={state.kind === "failed" ? state.message : undefined} />
            {state.kind === "failed" && (
              <Button size="sm" variant="secondary" onClick={() => setReload((n) => n + 1)}>
                {t("tag.retry")}
              </Button>
            )}
            {state.kind === "loading" && <Spinner size={16} />}
          </Row>
        </Group>
      </PaneSection>
    );
  }
  return <TagEditor view={state.view} onSaved={() => setReload((n) => n + 1)} locked={locked} />;
}

type Request = () => Promise<{ ok: true }>;
type Save = (request: Request) => Promise<boolean>;

interface TagEditorProps {
  view: TagView;
  onSaved: () => void;
  locked: boolean;
}

function TagEditor({ view, onSaved, locked }: TagEditorProps) {
  const [editing, setEditing] = React.useState<TagAssistant | "new" | null>(null);

  /* One request is one save: the dialog and every row reload the whole tag
   * afterwards so the list and the person's clearance agree with the file. */
  const save: Save = async (request) => {
    try {
      await request();
      onSaved();
      return true;
    } catch (error) {
      toast.status(error instanceof ApiError ? error.message : String(error));
      return false;
    }
  };

  return (
    <PaneSection>
      <BotsSection view={view} locked={locked} save={save} onEdit={setEditing} />
      <ClearanceSection view={view} locked={locked} save={save} />
      <SkillsSection view={view} locked={locked} save={save} />
      <AsksSection view={view} />
      {editing !== null && (
        <BotDialog
          bot={editing === "new" ? null : editing}
          taken={new Set(view.assistants.map((bot) => bot.slug))}
          locked={locked}
          save={save}
          onClose={() => setEditing(null)}
          onSaved={() => {
            setEditing(null);
            onSaved();
          }}
        />
      )}
    </PaneSection>
  );
}

/** The bot list. Creating and editing both open the same compact dialog. */
function BotsSection({
  view,
  locked,
  save,
  onEdit,
}: {
  view: TagView;
  locked: boolean;
  save: Save;
  onEdit: (bot: TagAssistant | "new") => void;
}) {
  const t = useT();
  return (
    <>
      <div className="flex items-center justify-between gap-2 px-1.5">
        <GroupTitle className="pb-0">{t("tag.bots.title")}</GroupTitle>
        <Button size="sm" disabled={locked} onClick={() => onEdit("new")}>
          <HugeiconsIcon icon={PlusSignIcon} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("tag.bots.new")}
        </Button>
      </div>
      <Group>
        {view.assistants.length === 0 && (
          <Row last>
            <RowText title={t("tag.bots.empty")} />
          </Row>
        )}
        {view.assistants.map((bot, index) => (
          <BotRow key={bot.slug} bot={bot} last={index === view.assistants.length - 1} locked={locked} save={save} onEdit={onEdit} />
        ))}
      </Group>
      <GroupCaption>{t("tag.bots.summary")}</GroupCaption>
    </>
  );
}

function BotRow({
  bot,
  last,
  locked,
  save,
  onEdit,
}: {
  bot: TagAssistant;
  last: boolean;
  locked: boolean;
  save: Save;
  onEdit: (bot: TagAssistant) => void;
}) {
  const t = useT();
  const editable = !locked && (canUse("admin") || bot.owner !== "everyone");
  return (
    <Row last={last}>
      <BotAvatar bot={bot} />
      <RowText title={bot.display} detail={`@${bot.slug}${bot.prompt !== "" ? ` — ${bot.prompt}` : ""}`} />
      <RowValue>
        <VisibilityBadge visibility={bot.clearance} hint={TAG_VISIBILITY_HINTS[bot.clearance]} />
        <NativeSelect
          aria-label={t("tag.assistants.model")}
          value={bot.model ?? ""}
          disabled={!editable}
          onChange={(event) => void save(() => putTagAssistant({ ...bot, model: event.target.value }))}
        >
          <NativeSelectOption value="">{t("tag.assistants.modelDefault", { model: DEFAULT_UNSLOTH_MODEL })}</NativeSelectOption>
          {unslothModelsByTps().map((model) => (
            <NativeSelectOption key={model.id} value={model.id}>
              {model.id} · {model.tps.toFixed(1)} {t("tag.assistants.tps")}
            </NativeSelectOption>
          ))}
        </NativeSelect>
        <Badge variant={bot.enabled ? "outline" : "secondary"}>{t(bot.enabled ? "tag.assistants.on" : "tag.assistants.off")}</Badge>
        <Button size="sm" variant="ghost" disabled={!editable} onClick={() => onEdit(bot)}>
          <HugeiconsIcon icon={PencilEdit02Icon} className="size-4" aria-hidden="true" />
          {t("tag.bots.edit")}
        </Button>
        {bot.enabled && (
          <Button
            size="sm"
            variant="ghost"
            disabled={!editable}
            onClick={() => void save(() => putTagAssistant({ ...bot, enabled: false }))}
          >
            <HugeiconsIcon icon={Cancel01Icon} className="size-4" aria-hidden="true" />
            {t("tag.assistants.disable")}
          </Button>
        )}
      </RowValue>
    </Row>
  );
}

/** A stable slug from the name; an edit keeps its existing one so the chat
 *  participant and the queue's jobs keep pointing at the same bot. */
function uniqueSlug(name: string, taken: ReadonlySet<string>, keep?: string): string {
  if (keep !== undefined) return keep;
  const base =
    name
      .trim()
      .toLowerCase()
      .normalize("NFKD")
      .replace(/[^a-z0-9]+/g, "-")
      .replace(/^-|-$/g, "")
      .slice(0, 48) || "bot";
  let slug = base;
  let n = 2;
  while (taken.has(slug)) slug = `${base}-${n++}`;
  return slug;
}

/** New bot and edit bot: one dialog, no inline form, no terms notice. */
function BotDialog({
  bot,
  taken,
  locked,
  save,
  onClose,
  onSaved,
}: {
  bot: TagAssistant | null;
  taken: ReadonlySet<string>;
  locked: boolean;
  save: Save;
  onClose: () => void;
  onSaved: () => void;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const nameId = React.useId();
  const [name, setName] = React.useState(bot?.display ?? "");
  const [color, setColor] = React.useState<TagBotColor>(() => colorOf(bot?.color));
  const [icon, setIcon] = React.useState<TagBotIcon>(() => iconOf(bot?.icon));
  const [clearance, setClearance] = React.useState<Visibility>(bot?.clearance ?? "internal");
  const [busy, setBusy] = React.useState(false);
  const editing = bot !== null;
  const slug = React.useMemo(() => uniqueSlug(name, taken, bot?.slug), [name, taken, bot?.slug]);
  const canSave = name.trim() !== "" && !locked && !busy;

  const submit = async (event: React.FormEvent<HTMLFormElement>): Promise<void> => {
    event.preventDefault();
    if (!canSave) return;
    setBusy(true);
    const ok = await save(() =>
      putTagAssistant({
        slug,
        display: name.trim(),
        prompt: bot?.prompt ?? "",
        clearance,
        color,
        icon,
        ...(bot !== null && { owner: bot.owner, enabled: bot.enabled, model: bot.model ?? "" }),
      }),
    );
    setBusy(false);
    if (ok) onSaved();
  };

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      dismissible={!busy}
      labelledBy={titleId}
      describedBy={bodyId}
      dialogClassName="w-[min(24rem,calc(100vw-2rem))]"
      data-bot-dialog
    >
      <form onSubmit={(event) => void submit(event)}>
        <DialogHeader>
          <div className="flex items-start justify-between gap-3">
            <span
              className={cn("inline-grid size-14 shrink-0 place-items-center rounded-card text-white", COLOR_BG[color])}
              data-bot-preview
              data-bot-color={color}
              data-bot-icon={icon}
              aria-hidden="true"
            >
              <HugeiconsIcon icon={ICONS[icon]} size={28} strokeWidth={1.7} color="currentColor" />
            </span>
            <Button type="button" size="icon-sm" variant="ghost" aria-label={t("tag.bots.close")} disabled={busy} onClick={onClose}>
              <HugeiconsIcon icon={Cancel01Icon} className="size-4" aria-hidden="true" />
            </Button>
          </div>
          <DialogTitle id={titleId}>{t(editing ? "tag.bots.editTitle" : "tag.bots.newTitle")}</DialogTitle>
          <DialogDescription id={bodyId}>{t("tag.bots.newBody")}</DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-4">
          <Field>
            <FieldLabel htmlFor={nameId}>{t("tag.bots.name")}</FieldLabel>
            <Input id={nameId} value={name} onChange={(event) => setName(event.target.value)} maxLength={64} required autoFocus />
          </Field>
          <Field>
            <FieldLabel>{t("tag.bots.color")}</FieldLabel>
            <ToggleGroup
              variant="outline"
              value={color}
              onValueChange={(value) => setColor(value as TagBotColor)}
              className="w-full flex-wrap justify-start"
              aria-label={t("tag.bots.color")}
            >
              {TAG_BOT_COLORS.map((one) => (
                <ToggleGroupItem key={one} value={one} className="size-8 rounded-full p-0 data-[state=on]:ring-2 data-[state=on]:ring-accent" data-bot-color={one} aria-label={one}>
                  <span className={cn("size-5 rounded-full border border-line", COLOR_BG[one])} />
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Field>
          <Field>
            <FieldLabel>{t("tag.bots.icon")}</FieldLabel>
            <ToggleGroup
              variant="outline"
              value={icon}
              onValueChange={(value) => setIcon(value as TagBotIcon)}
              className="w-full flex-wrap justify-start"
              aria-label={t("tag.bots.icon")}
            >
              {TAG_BOT_ICONS.map((one) => (
                <ToggleGroupItem key={one} value={one} className="size-9 data-[state=on]:bg-accent-wash data-[state=on]:ring-1 data-[state=on]:ring-accent" data-bot-icon={one} aria-label={one}>
                  <HugeiconsIcon icon={ICONS[one]} size={17} strokeWidth={1.6} color="currentColor" aria-hidden="true" />
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Field>
          <VisibilityField value={clearance} onChange={setClearance} disabled={locked} hints={TAG_VISIBILITY_HINTS} />
        </DialogBody>
        <DialogFooter className="border-t-0 pt-0">
          <Button type="submit" className="w-full" disabled={!canSave}>
            {busy && <Spinner size={14} />}
            {t(editing ? "tag.bots.save" : "tag.bots.create")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}

/** What the person's own companion reads as them, in Git's three words. */
function ClearanceSection({ view, locked, save }: { view: TagView; locked: boolean; save: Save }) {
  const t = useT();
  return (
    <Group>
      <GroupTitle>{t("tag.clearance.title")}</GroupTitle>
      <GroupCaption>{t("tag.clearance.summary")}</GroupCaption>
      <StackRow last>
        <VisibilityField
          value={view.clearance}
          disabled={locked}
          hints={TAG_VISIBILITY_HINTS}
          onChange={(next) => void save(() => putTagClearance(next))}
        />
      </StackRow>
    </Group>
  );
}

/** The skills: the seeded LosOS ones, then anyone's own. */
function SkillsSection({ view, locked, save }: { view: TagView; locked: boolean; save: Save }) {
  const t = useT();
  const [slug, setSlug] = React.useState("");
  const [display, setDisplay] = React.useState("");
  const [prompt, setPrompt] = React.useState("");
  const addable = slug.trim() !== "" && display.trim() !== "" && prompt.trim() !== "" && !locked;
  return (
    <Group>
      <GroupTitle>{t("tag.skills.title")}</GroupTitle>
      <GroupCaption>{t("tag.skills.summary")}</GroupCaption>
      <ul>
        {view.skills.map((skill, index) => (
          <SkillRow key={`${skill.owner}/${skill.slug}`} skill={skill} last={index === view.skills.length - 1} save={save} />
        ))}
      </ul>
      <form
        className="flex flex-col gap-2 p-3.5"
        onSubmit={(event) => {
          event.preventDefault();
          void save(() => putTagSkill({ slug: slug.trim(), display: display.trim(), prompt: prompt.trim() })).then((ok) => {
            if (!ok) return;
            setSlug("");
            setDisplay("");
            setPrompt("");
          });
        }}
      >
        <div className="flex flex-wrap items-center gap-2">
          <Input aria-label={t("tag.skills.slug")} value={slug} onChange={(event) => setSlug(event.target.value)} placeholder={t("tag.skills.slug")} className="w-40" disabled={locked} />
          <Input aria-label={t("tag.skills.display")} value={display} onChange={(event) => setDisplay(event.target.value)} placeholder={t("tag.skills.display")} className="w-56" disabled={locked} />
          <Button size="sm" type="submit" disabled={!addable}>
            {t("tag.add")}
          </Button>
        </div>
        <Input aria-label={t("tag.skills.prompt")} value={prompt} onChange={(event) => setPrompt(event.target.value)} placeholder={t("tag.skills.prompt")} className="min-w-0 flex-1" disabled={locked} />
      </form>
    </Group>
  );
}

function SkillRow({ skill, last, save }: { skill: TagSkill; last: boolean; save: Save }) {
  const t = useT();
  return (
    <Row last={last}>
      <RowText title={skill.display} detail={skill.prompt} />
      <RowValue>
        <Badge variant={skill.builtin ? "outline" : "secondary"}>{t(skill.builtin ? "tag.skills.builtin" : "tag.skills.own")}</Badge>
        <Button size="sm" variant="ghost" onClick={() => void save(() => deleteTagSkill(skill.slug))}>
          <HugeiconsIcon icon={Cancel01Icon} className="size-4" aria-hidden="true" />
          {t("tag.delete")}
        </Button>
      </RowValue>
    </Row>
  );
}

/** The asks and the conversations that came out of them. */
function AsksSection({ view }: { view: TagView }) {
  const t = useT();
  const rows = [
    ...view.jobs.map((job) => ({ id: job.id, kind: t("tag.jobs.row"), person: job.person, assistant: job.assistant, question: job.question, answer: job.answer, state: job.state })),
    ...view.conversations.map((one) => ({ id: one.id, kind: t("tag.asks.done"), person: one.person, assistant: one.assistant, question: one.question, answer: one.answer, state: "done" })),
  ];
  return (
    <Group>
      <GroupTitle>{t("tag.asks.title")}</GroupTitle>
      <GroupCaption>{t("tag.asks.summary")}</GroupCaption>
      <ul>
        {rows.length === 0 && (
          <Row last>
            <RowText title={t("tag.asks.empty")} />
          </Row>
        )}
        {rows.map((row, index) => (
          <Row key={row.id} last={index === rows.length - 1}>
            <RowText title={row.question} detail={row.answer !== "" ? row.answer : undefined} />
            <RowValue>
              <span className="text-muted text-[12px]">
                {row.person} → {row.assistant.replace("tag-", "")}
              </span>
              <Badge variant="outline">{row.state}</Badge>
            </RowValue>
          </Row>
        ))}
      </ul>
    </Group>
  );
}
