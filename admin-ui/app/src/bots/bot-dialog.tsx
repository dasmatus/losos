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
  Robot01Icon,
  Shield01Icon,
  SparklesIcon,
  StarIcon,
  Sun01Icon,
} from "@hugeicons/core-free-icons";
import {
  DEFAULT_TAG_BOT_COLOR,
  DEFAULT_TAG_BOT_ICON,
  putTagAssistant,
  TAG_BOT_COLORS,
  TAG_BOT_ICONS,
  type TagAssistant,
  type TagBotColor,
  type TagBotIcon,
  type Visibility,
} from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { VisibilityField } from "@/components/visibility";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/progress";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { cn } from "@/lib/utils";

/* The one New Bot / Edit Bot dialog. Settings > LosOS Tag and the "Message
 * someone" picker in LosOS Chat both open it: no second form, no terms notice.
 * A null `bot` is a create, an existing one is an edit. Visibility is Git's
 * three-word scale, shared through components/visibility.tsx, never a
 * free-text level. */

export type BotRequest = () => Promise<{ ok: true }>;
/** Save one request; true when it landed, false when it was refused. The
 *  caller owns the toast, so both entry points report a failure the same way. */
export type BotSave = (request: BotRequest) => Promise<boolean>;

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
export const TAG_VISIBILITY_HINTS: Record<Visibility, MessageKey> = {
  private: "tag.visibility.privateHint",
  internal: "tag.visibility.internalHint",
  public: "tag.visibility.publicHint",
};

export function colorOf(value: string | undefined): TagBotColor {
  return TAG_BOT_COLORS.find((color) => color === value) ?? DEFAULT_TAG_BOT_COLOR;
}

export function iconOf(value: string | undefined): TagBotIcon {
  return TAG_BOT_ICONS.find((icon) => icon === value) ?? DEFAULT_TAG_BOT_ICON;
}

/** A bot's mascot on its colour, as a compact avatar. */
export function BotAvatar({ bot, className }: { bot: TagAssistant; className?: string }) {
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

export interface BotDialogProps {
  /** null creates a bot; an existing assistant is edited. */
  bot: TagAssistant | null;
  /** Slugs already in use, so a new name cannot overwrite another bot. */
  taken: ReadonlySet<string>;
  locked: boolean;
  save: BotSave;
  onClose: () => void;
  onSaved: () => void;
}

/** New bot and edit bot: one dialog, no inline form, no terms notice. */
export function BotDialog({ bot, taken, locked, save, onClose, onSaved }: BotDialogProps) {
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
                <ToggleGroupItem key={one} value={one} className="size-8 rounded-full p-0 data-[state=on]:ring-2 data-[state=on]:ring-accent" data-bot-color={one} aria-label={t(`tag.bots.color.${one}` as MessageKey)}>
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
                <ToggleGroupItem key={one} value={one} className="size-9 data-[state=on]:bg-accent-wash data-[state=on]:ring-1 data-[state=on]:ring-accent" data-bot-icon={one} aria-label={t(`tag.bots.icon.${one}` as MessageKey)}>
                  <HugeiconsIcon icon={ICONS[one]} size={17} strokeWidth={1.6} color="currentColor" aria-hidden="true" />
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
          </Field>
          <VisibilityField value={clearance} onChange={setClearance} disabled={locked} hints={TAG_VISIBILITY_HINTS} label="tag.visibility.label" />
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
