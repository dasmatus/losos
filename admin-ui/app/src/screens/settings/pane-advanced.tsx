import * as React from "react";
import { Link, useInRouterContext } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/input";
import type { OptionDoc, OptionEditor, OptionValue, SettingsResponse } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { onPane } from "@/lib/on-pane";
import {
  nixUnquote,
  featurePaneOwns,
  OWNED,
  toLiteral,
} from "@/lib/option-value";
import { paneHref } from "@/lib/routes";
import { AdvancedText } from "./advanced-text";
import { AdvancedToolbar, type AdvancedView } from "./advanced-toolbar";
import { DangerDialog } from "./danger-dialog";
import { firstOff, needsText } from "./needs";
import { ValueEditor } from "./option-editor";
import { fold, matches } from "./option-search";
import { paneById } from "./panes";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue } from "./rows";
import { heldByGateway } from "@/lib/managed";
import type { SettingsForm } from "./use-settings-form";
import { Info, X } from "@keyline-icons/react";

/* Every option this box declares, as rows with a typed editor each.
 *
 * The rows are not written here. lososd serves GET /api/options, the
 * document nix/options-doc.nix generates from the losos.* declarations
 * (name, type, default, description, the value the box runs with), joined
 * with what modules/overrides.nix currently assigns. So an option added to
 * modules/options.nix appears on this pane on the next update without anyone
 * listing it, and the pane cannot describe one differently from the module
 * that declares it. What the pane adds is the editor per kind
 * (lib/option-value.ts), and tests/advanced.browser.mjs renders the real
 * document and fails on any row it cannot draw.
 *
 * A row whose option takes effect only under another (`needs` in the
 * document: the two federation switches need disk sharing) is greyed while
 * that one is off in the draft, with a line saying why. It turns back on the
 * moment the draft turns the other one on, before Apply.
 *
 * Three kinds of row:
 *   - an option one of the other panes owns (lib/option-value.ts, OWNED
 *     and onPane, plus the Features pane's derived rows) shows its value
 *     and links to that pane, so there is one editor per setting and the
 *     two cannot disagree.
 *   - a read-only option (set by the installer at normal priority, or a
 *     package the build chose) shows its value and says who owns it.
 *   - everything else edits one line of overrides.nix through form.extra.
 *     Unset means the default; "Use default" removes the line rather than
 *     writing the default's value, so a default that changes with an update
 *     is followed.
 *
 * The options marked dangerous (nix/options-doc.nix) ask once per option
 * per visit before the first change goes into the draft: a wrong value for
 * one of them leaves a box with no shell to recover from. Text fields commit
 * on blur or Enter, not per keystroke, so the question is asked about a
 * value and not about its first character.
 */

export function AdvancedPane({ form }: { form: SettingsForm }) {
  const t = useT();
  const [search, setSearch] = React.useState("");
  const [view, setView] = React.useState<AdvancedView>("list");
  const options = form.options;
  const disabled = form.locked || !form.ready;

  /* The dangerous options the owner has already said yes to this visit, and
   * the change waiting on the dialog. `revision` bumps when a change is
   * declined so a text editor holding the declined text goes back to the
   * draft's value. */
  const [confirmed, setConfirmed] = React.useState<ReadonlySet<string>>(() => new Set());
  const [pending, setPending] = React.useState<{ name: string; commit: () => void } | null>(null);
  const [revision, setRevision] = React.useState(0);

  const guard = React.useCallback(
    (option: OptionDoc, commit: () => void) => {
      if (!option.danger || confirmed.has(option.name)) {
        commit();
        return;
      }
      setPending({ name: option.name, commit });
    },
    [confirmed],
  );

  /* The same question for every dangerous option a text changes at once. */
  const guardAll = (names: readonly string[], commit: () => void) => {
    const asked = options?.options.filter((one) => one.danger && names.includes(one.name) && !confirmed.has(one.name)) ?? [];
    if (asked.length === 0) commit();
    else setPending({ name: asked.map((one) => one.name).join(", "), commit });
  };

  const decline = () => {
    setPending(null);
    setRevision((n) => n + 1);
  };
  const accept = () => {
    if (pending === null) return;
    setConfirmed((current) => new Set([...current, ...pending.name.split(", ")]));
    pending.commit();
    setPending(null);
  };

  // The notice above the pane says why the box gave none.
  if (options === null) return null;

  if (!options.available) {
    return (
      <Alert>
        <KeylineIcon icon={Info} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        <AlertDescription>{t("advanced.unavailable")}</AlertDescription>
      </Alert>
    );
  }

  const query = fold(search.trim());
  const shown = options.options.filter((option) => !option.hidden && matches(option, query));
  const listed = view === "list";
  const groups = listed ? groupBy(shown) : [];
  const strays = options.stray.filter((stray) => stray.key in form.extra);

  return (
    <>
      <AdvancedToolbar search={search} onSearch={setSearch} count={shown.length} view={view} onView={setView} />

      {!listed && form.draft !== null && (
        <AdvancedText form={form} options={options} draft={form.draft} disabled={disabled} ask={guardAll} onDone={() => setView("list")} />
      )}

      {listed && shown.length === 0 && (
        <p className="px-1.5 py-6 text-center text-[13px] text-ink" role="status">
          {t("advanced.search.noMatch", { query: search.trim() })}
        </p>
      )}

      {groups.map(([group, rows]) => (
        <PaneSection key={group} title={group === "general" ? t("advanced.group.general") : `losos.${group}`}>
          <Group>
            {rows.map((option, index) => (
              <OptionRow
                key={`${option.name}:${revision}`}
                option={option}
                form={form}
                disabled={disabled || heldByGateway(form, option)}
                guard={guard}
                last={index === rows.length - 1}
              />
            ))}
          </Group>
        </PaneSection>
      ))}

      {listed && strays.length > 0 && query.length === 0 && (
        <PaneSection title={t("advanced.stray.title")}>
          <Group className="border-crit/35">
            {strays.map((stray, index) => (
              <Row key={stray.key} last={index === strays.length - 1} data-option={stray.key} data-kind="stray">
                <RowText
                  title={
                    <span className="numeric text-[13px]">
                      losos.{stray.key} = {stray.value};
                    </span>
                  }
                  detail={<Badge variant="destructive">{t("advanced.badge.stray")}</Badge>}
                />
                <Button
                  variant="secondary"
                  size="sm"
                  disabled={disabled}
                  onClick={() => form.setExtra(stray.key, null)}
                >
                  {t("advanced.stray.remove")}
                </Button>
              </Row>
            ))}
          </Group>
          <GroupCaption>{t("advanced.stray.caption")}</GroupCaption>
        </PaneSection>
      )}

      {listed && query.length === 0 && (
        <PaneSection>
          <GroupCaption className="pt-0">{t("advanced.caption")}</GroupCaption>
          <GroupCaption>
            {t("advanced.commits")}{" "}
            <PaneLink pane="history" className="text-accent underline-offset-4 hover:underline">
              {t(paneById("history").labelKey)}
            </PaneLink>
          </GroupCaption>
          {Object.entries(options.excluded).map(([prefix, reason]) => (
            <GroupCaption key={prefix}>{t("advanced.excluded", { prefix, reason })}</GroupCaption>
          ))}
        </PaneSection>
      )}

      <DangerDialog names={pending?.name ?? null} onKeep={decline} onChange={accept} />
    </>
  );
}

// ── Rows ──────────────────────────────────────────────────────────────────

type Guard = (option: OptionDoc, commit: () => void) => void;

function OptionRow({
  option,
  form,
  disabled,
  guard,
  last,
}: {
  option: OptionDoc;
  form: SettingsForm;
  disabled: boolean;
  guard: Guard;
  last: boolean;
}) {
  const t = useT();
  const controlId = React.useId();
  const errorId = React.useId();
  const owned = OWNED[option.name];
  const extraRaw = form.extra[option.name] ?? null;
  const problem = form.extraProblems[option.name] ?? null;
  const defaultRaw = toLiteral(option.editor, option.default);

  /* What the row edits: the extra line. An owned option always counts as
   * set once the form has loaded, since the form writes its line. */
  const raw = extraRaw;
  const isSet = extraRaw !== null || (owned !== undefined && form.draft !== null);

  const commit = (next: string | null) => {
    /* A value that is the default, on an option the box had unset, stays
     * unset: toggling a switch off and on again is no change, and the file
     * does not gain a line restating a default it already follows. */
    if (next !== null && next === defaultRaw && !(option.name in form.savedExtra)) next = null;
    form.setExtra(option.name, next);
  };

  /* Drawn with its own editor on another pane: shown here with a link. The
   * Features pane's rows are derived from the document (featurePaneOwns),
   * not listed anywhere. */
  const otherPane = onPane(option.name);
  const elsewhere = otherPane !== undefined || featurePaneOwns(option);
  const editable = !option.readOnly && owned === undefined && !elsewhere;
  const off = firstOff(form, option);
  const gated = off !== null;

  const badges = (
    <span className="mt-1 flex flex-wrap gap-1.5">
      {option.danger && <Badge variant="warn">{t("advanced.badge.danger")}</Badge>}
      {option.fixed !== null && (
        <Badge variant="outline">
          {option.fixed === "installer"
            ? t("advanced.badge.installer")
            : t("advanced.badge.fixed", { owner: option.fixed })}
        </Badge>
      )}
      {option.editor.kind === "opaque" && <Badge variant="outline">{t("advanced.badge.flake")}</Badge>}
      {(editable || elsewhere) && isSet && owned === undefined && <Badge variant="local">{t("advanced.badge.set")}</Badge>}
      {gated && <Badge variant="warn">{t("advanced.badge.needs")}</Badge>}
    </span>
  );

  const detail = (
    <>
      <span className="numeric block text-[12px]">
        {option.defaultText === null
          ? t("advanced.row.noDefault")
          : t("advanced.row.default", { text: option.defaultText })}
        {" · "}
        {t("advanced.row.running", { text: describe(option.editor, option.current, t) })}
      </span>
      {off !== null && (
        <span className="mt-1 block text-[12.5px] text-warn" data-testid="option-needs">
          {t(needsText(form, off), { name: off })}
        </span>
      )}
      {badges}
    </>
  );

  return (
    <Row
      last={last}
      className="max-sm:flex-col max-sm:items-stretch"
      data-option={option.name}
      data-kind={option.editor.kind}
      data-set={isSet ? "true" : "false"}
      data-gated={gated ? "true" : undefined}
    >
      <RowText
        htmlFor={editable ? controlId : undefined}
        title={<span className="numeric text-[13px]">losos.{option.name}</span>}
        hint={option.description.trim() === "" ? undefined : <span className="block whitespace-pre-line">{option.description.trim()}</span>}
        detail={detail}
      />
      <div className="flex shrink-0 flex-col items-end gap-1.5 max-sm:items-stretch">
        {option.readOnly ? (
          <RowValue className="max-w-[18rem] text-right whitespace-normal break-all">
            {describe(option.editor, option.current, t)}
          </RowValue>
        ) : owned !== undefined ? (
          <>
            <RowValue className="text-ink">{describe(option.editor, draftValue(form, owned.key), t)}</RowValue>
            <PaneLink pane={owned.pane} className="text-[12.5px] text-accent underline-offset-4 hover:underline">
              {t("advanced.owned.changeIn", { pane: t(paneById(owned.pane).labelKey) })}
            </PaneLink>
          </>
        ) : elsewhere ? (
          <>
            <RowValue className="text-ink">{describeLiteral(raw ?? defaultRaw, t)}</RowValue>
            <PaneLink
              pane={otherPane ?? "features"}
              hash={otherPane === "apps" ? appFold(option.name) : undefined}
              className="text-[12.5px] text-accent underline-offset-4 hover:underline"
            >
              {t("advanced.owned.changeIn", { pane: t(paneById(otherPane ?? "features").labelKey) })}
            </PaneLink>
          </>
        ) : (
          <>
            <ValueEditor
              id={controlId}
              name={option.name}
              editor={option.editor}
              raw={raw}
              defaultRaw={defaultRaw}
              disabled={disabled || gated}
              invalid={problem !== null}
              errorId={errorId}
              onChange={(next) => guard(option, () => commit(next))}
            />
            {owned === undefined && isSet && (
              <Button
                variant="ghost"
                size="xs"
                disabled={disabled || gated}
                onClick={() => guard(option, () => commit(null))}
              >
                <KeylineIcon icon={X} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                {t("advanced.useDefault")}
              </Button>
            )}
            <FieldError id={errorId}>{problem}</FieldError>
          </>
        )}
      </div>
    </Row>
  );
}

function draftValue(form: SettingsForm, key: keyof SettingsResponse): OptionValue {
  const draft = form.draft;
  if (draft === null) return null;
  const value = draft[key];
  return typeof value === "number" && Number.isNaN(value) ? null : value;
}

// ── Helpers ───────────────────────────────────────────────────────────────

/* The value a document carries, as a sentence fragment for the row: on/off
 * for a switch, the text for a string, a package's name, a list joined. */
function describe(editor: OptionEditor, value: OptionValue, t: ReturnType<typeof useT>): string {
  if (value === null) return t("advanced.none");
  if (typeof value === "boolean") return value ? t("advanced.on") : t("advanced.off");
  if (typeof value === "number") return editor.kind === "float" && Number.isInteger(value) ? value.toFixed(1) : String(value);
  if (typeof value === "string") return value.length === 0 ? '""' : value;
  if (Array.isArray(value)) return value.length === 0 ? t("advanced.none") : value.map((v) => describe(editor, v, t)).join(", ");
  if ("package" in value) return value.package;
  return value.nix;
}

/* A literal from overrides.nix as the same fragment: on/off, a string's
 * text, a number as written. */
function describeLiteral(raw: string | null, t: ReturnType<typeof useT>): string {
  if (raw === null || raw === "null") return t("advanced.none");
  if (raw === "true") return t("advanced.on");
  if (raw === "false") return t("advanced.off");
  return nixUnquote(raw) ?? raw;
}

/* Rows by group, in the document's order (sorted by name, so the groups are
 * alphabetical) with the top-level options first. */
function groupBy(options: readonly OptionDoc[]): [string, OptionDoc[]][] {
  const groups = new Map<string, OptionDoc[]>();
  for (const option of options) {
    const rows = groups.get(option.group);
    if (rows === undefined) groups.set(option.group, [option]);
    else rows.push(option);
  }
  const general = groups.get("general");
  groups.delete("general");
  const rest = [...groups.entries()].sort(([a], [b]) => a.localeCompare(b));
  return general === undefined ? rest : [["general", general], ...rest];
}

/* The Apps pane keeps each app's settings in its own fold (src/store/landing-page.tsx),
 * opened by the link's hash. */
function appFold(name: string): string | undefined {
  if (name.startsWith("cloud.")) return "cloud";
  if (name.startsWith("repos.")) return "repos";
  return undefined;
}

/* A link to another pane: the router's Link when there is a router above
 * (the app), a plain anchor otherwise (a test rendering the screen alone). */
function PaneLink({
  pane,
  hash,
  className,
  children,
}: {
  pane: Parameters<typeof paneHref>[0];
  /** A fold on that pane to open, such as the Apps pane's `cloud`. */
  hash?: string;
  className?: string;
  children: React.ReactNode;
}) {
  const href = paneHref(pane) + (hash === undefined ? "" : `#${hash}`);
  const routed = useInRouterContext();
  return routed ? (
    <Link to={href} className={className}>
      {children}
    </Link>
  ) : (
    <a href={href} className={className}>
      {children}
    </a>
  );
}
