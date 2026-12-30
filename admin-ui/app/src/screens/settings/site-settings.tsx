import * as React from "react";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { nixString, type OptionDoc } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { heldByGateway } from "@/lib/managed";
import { nixUnquote, toLiteral } from "@/lib/option-value";
import { NumberRow } from "./number-row";
import { Group, GroupCaption, PaneSection, Row, RowText, SwitchRow } from "./rows";
import type { SettingsForm } from "./use-settings-form";

/* The box-wide settings of LosOS Cloud and LosOS Repos, on the Apps pane,
 * each inside that app's accordion.
 *
 * What an administrator would otherwise change in an app's own admin
 * pages: `losos.cloud.trashDays` for LosOS Cloud and the
 * `losos.repos.site.*` options for LosOS Repos (modules/options.nix), edited as a line of
 * overrides.nix through form.extra, exactly as the Advanced pane edits it:
 * the same draft, the same Apply, the same gate in lososd, the same commit
 * in the box's history. The Advanced pane shows these rows with a link back
 * here (lib/option-value.ts, ON_PANE) rather than a second editor.
 *
 * A row is drawn only when the box's option document declares its option:
 * an older box would refuse the line at Apply.
 *
 * Unset is the default. Choosing the default value, or clearing a number
 * field, removes the option's line, so the file never carries a line that
 * only restates a default.
 */

const PRIVATE: readonly (readonly [string, MessageKey])[] = [
  ["last", "panes.apps.site.private.last"],
  ["private", "panes.apps.site.private.private"],
  ["public", "panes.apps.site.private.public"],
];

/** One option's row state: the literal the draft holds, else the default's. */
export interface Slot {
  option: OptionDoc;
  /** The literal in force: the draft's line, else the default's. */
  raw: string | null;
  disabled: boolean;
  problem: string | null;
  set: (next: string | null) => void;
}

/** What the rows need from a form: the box's own settings form, or the
 *  edge's form over GET /api/site (src/manage/), whose draft is null. */
export type SiteForm = Pick<
  SettingsForm,
  "draft" | "options" | "extra" | "extraProblems" | "locked" | "ready" | "fixed" | "setExtra"
>;

export function slotFor(form: SiteForm, name: string): Slot | null {
  const option = form.options?.options.find((candidate) => candidate.name === name);
  if (option === undefined || option.readOnly) return null;
  const defaultRaw = toLiteral(option.editor, option.default);
  return {
    option,
    raw: form.extra[name] ?? defaultRaw,
    disabled: form.locked || !form.ready || heldByGateway(form, option),
    problem: form.extraProblems[name] ?? null,
    // The default is no line at all, so a default that changes with an
    // update is followed.
    set: (next) => form.setExtra(name, next === defaultRaw ? null : next),
  };
}

/** Whether the box declares any of `app`'s settings, so the pane can leave
 *  out an accordion that would hold nothing. */
export function hasSiteSettings(form: SiteForm, app: "cloud" | "repos"): boolean {
  const own = (name: string) =>
    app === "cloud"
      ? name === "cloud.trashDays"
      : name.startsWith("repos.site.");
  return form.options?.options.some((o) => !o.readOnly && own(o.name)) ?? false;
}

/* One app's settings. Its name is on the accordion it sits in; a page with
 * no accordion (the edge's, src/manage/) names the app in `title` instead. */
export function SiteSettings({
  form,
  app,
  title,
}: {
  form: SiteForm;
  app: "cloud" | "repos";
  title?: string;
}) {
  const t = useT();
  const cloud = {
    trash: slotFor(form, "cloud.trashDays"),
  };
  const repos = {
    signIn: slotFor(form, "repos.site.requireSignIn"),
    private: slotFor(form, "repos.site.defaultPrivate"),
    push: slotFor(form, "repos.site.pushCreate"),
  };
  const ids = {
    trash: React.useId(),
    signIn: React.useId(),
    private: React.useId(),
    push: React.useId(),
  };

  const cloudRows = cloud.trash !== null;
  const reposRows = Object.values(repos).some((slot) => slot !== null);

  return (
    <>
      {app === "cloud" && cloudRows && (
        <PaneSection data-testid="site-cloud" title={title}>
          <Group>
            {cloud.trash !== null && (
              <NumberRow
                id={ids.trash}
                slot={cloud.trash}
                title={t("panes.apps.site.trash")}
                unit={t("panes.apps.site.days")}
                empty={t("panes.apps.site.trashDefault")}
                last
              />
            )}
          </Group>
          <GroupCaption>{t("panes.apps.site.cloudCaption")}</GroupCaption>
        </PaneSection>
      )}

      {app === "repos" && reposRows && (
        <PaneSection data-testid="site-repos" title={title}>
          <Group>
            {repos.signIn !== null && (
              <BoolRow
                id={ids.signIn}
                slot={repos.signIn}
                title={t("panes.apps.site.signIn")}
                description={t("panes.apps.site.signInDetail")}
              />
            )}
            {repos.private !== null && (
              <SelectRow
                id={ids.private}
                slot={repos.private}
                title={t("panes.apps.site.private")}
                choices={PRIVATE.map(([value, key]) => [value, t(key)] as const)}
              />
            )}
            {repos.push !== null && (
              <BoolRow id={ids.push} slot={repos.push} title={t("panes.apps.site.push")} last />
            )}
          </Group>
          <GroupCaption>{t("panes.apps.site.reposCaption")}</GroupCaption>
        </PaneSection>
      )}
    </>
  );
}

// ── Rows ──────────────────────────────────────────────────────────────────

export function BoolRow({
  id,
  slot,
  title,
  description,
  off = false,
  last,
}: {
  id: string;
  slot: Slot;
  title: string;
  description?: string;
  /** Greyed because another row makes this one moot. */
  off?: boolean;
  last?: boolean;
}) {
  return (
    <SwitchRow
      id={id}
      option={slot.option.name}
      title={title}
      description={description}
      checked={slot.raw === "true"}
      disabled={slot.disabled || off}
      onCheckedChange={(on) => slot.set(on ? "true" : "false")}
      last={last}
    />
  );
}

/* A choice from a fixed list. `nullable`: the first choice, "", is null. */
export function SelectRow({
  id,
  slot,
  title,
  hint,
  choices,
  nullable = false,
  last,
}: {
  id: string;
  slot: Slot;
  title: string;
  hint?: string;
  choices: readonly (readonly [string, string])[];
  nullable?: boolean;
  last?: boolean;
}) {
  const value = slot.raw === null || slot.raw === "null" ? "" : (nixUnquote(slot.raw) ?? "");
  return (
    <Row last={last} data-option={slot.option.name} className="max-sm:flex-col max-sm:items-stretch">
      <RowText htmlFor={id} title={title} hint={hint} />
      <NativeSelect
        id={id}
        value={value}
        disabled={slot.disabled}
        aria-invalid={slot.problem !== null}
        onChange={(event) => {
          const next = event.target.value;
          slot.set(nullable && next === "" ? "null" : nixString(next));
        }}
      >
        {choices.map(([choice, label]) => (
          <NativeSelectOption key={choice} value={choice}>
            {label}
          </NativeSelectOption>
        ))}
      </NativeSelect>
    </Row>
  );
}
