import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { Cancel01Icon, PencilEdit02Icon, PlusSignIcon } from "@hugeicons/core-free-icons";
import {
  ApiError,
  canUse,
  deleteTagSkill,
  getTag,
  putTagAssistant,
  putTagClearance,
  putTagSkill,
  type TagAssistant,
  type TagSkill,
  type TagView,
} from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { Badge } from "@/components/ui/badge";
import { VisibilityBadge, VisibilityField } from "@/components/visibility";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/progress";
import { toast } from "@/components/ui/toast";
import { unslothModelsByTps, DEFAULT_UNSLOTH_MODEL } from "@/chat/unsloth-models";
import { BotAvatar, BotDialog, TAG_VISIBILITY_HINTS, type BotSave } from "@/bots/bot-dialog";
import { Group, GroupCaption, GroupTitle, PaneSection, Row, RowText, RowValue, StackRow } from "./rows";

/* LosOS Tag (backend/src/tag.rs): the bots people tag in LosOS Chat and the
 * visibility at which each may read. Visibility is Git's three-word scale —
 * private, internal, public — shared through components/visibility.tsx, never
 * a free-text level. The pane is a list of bots; the shared compact dialog in
 * bots/bot-dialog.tsx makes a new bot or edits an existing one (Chat opens the
 * same one). Skills and asks stay where they were. */

type Loading = { kind: "loading" } | { kind: "ready"; view: TagView } | { kind: "failed"; message: string };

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

type Save = BotSave;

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
          label="tag.visibility.label"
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
