import * as React from "react";
import { HugeiconsIcon, type IconSvgElement } from "@hugeicons/react";
import { Globe02Icon, LockIcon, UserGroupIcon } from "@hugeicons/core-free-icons";
import { Badge } from "@/components/ui/badge";
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { Visibility } from "@/lib/api";
import { cn } from "@/lib/utils";

/* One vocabulary for who may read: private, then internal, then public.
 * LosOS Git, LosOS Wiki and LosOS Tag all use it. The words come from Git's
 * catalogue so a person sees the same three choices everywhere; a tag only
 * ever reads, it never publishes. Keep the data attributes: the handbook's
 * picture harness and the browser checks find the control by them. */

export type { Visibility };

/** The three, in Git's order: private first, public last. */
export const VISIBILITIES: Visibility[] = ["private", "internal", "public"];

export const VISIBILITY: Record<Visibility, { icon: IconSvgElement; label: MessageKey; hint: MessageKey }> = {
  private: { icon: LockIcon, label: "git.visibility.private", hint: "git.visibility.privateHint" },
  internal: { icon: UserGroupIcon, label: "git.visibility.internal", hint: "git.visibility.internalHint" },
  public: { icon: Globe02Icon, label: "git.visibility.public", hint: "git.visibility.publicHint" },
};

/** Who may read, as a badge; `compact` is the icon alone. A feature may
 *  pass its own hint (Tag reads, Git pushes) but keeps Git's three labels. */
export function VisibilityBadge({
  visibility,
  compact = false,
  hint,
}: {
  visibility: Visibility;
  compact?: boolean;
  hint?: MessageKey;
}) {
  const t = useT();
  const v = VISIBILITY[visibility];
  return (
    <Badge variant="outline" className={cn(compact && "px-1.5 py-0")} data-visibility={visibility} title={t(hint ?? v.hint)}>
      <HugeiconsIcon
        icon={v.icon}
        size={compact ? 11 : 12}
        strokeWidth={1.5}
        color="currentColor"
        aria-hidden={compact ? undefined : true}
        aria-label={compact ? t(v.label) : undefined}
      />
      {!compact && t(v.label)}
    </Badge>
  );
}

/** The three visibilities to pick from, with what the chosen one means. */
export function VisibilityField({
  value,
  onChange,
  disabled = false,
  hints,
  label,
}: {
  value: Visibility;
  onChange: (v: Visibility) => void;
  disabled?: boolean;
  /** Per-feature explanation; missing values fall back to Git's wording. */
  hints?: Partial<Record<Visibility, MessageKey>>;
  /** Defaults to Git's "Who can see it"; Tag asks what the bot may read. */
  label?: MessageKey;
}) {
  const t = useT();
  const id = React.useId();
  return (
    <Field>
      <FieldLabel id={`${id}-label`}>{t(label ?? "git.visibility.label")}</FieldLabel>
      <ToggleGroup variant="outline" value={value} onValueChange={(v) => onChange(v as Visibility)} aria-labelledby={`${id}-label`} data-visibility-field>
        {VISIBILITIES.map((v) => (
          <ToggleGroupItem key={v} value={v} disabled={disabled}>
            <HugeiconsIcon icon={VISIBILITY[v].icon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t(VISIBILITY[v].label)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <FieldDescription>{t(hints?.[value] ?? VISIBILITY[value].hint)}</FieldDescription>
    </Field>
  );
}
