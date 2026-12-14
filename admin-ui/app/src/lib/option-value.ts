import { nixString, type OptionDoc, type OptionEditor, type OptionValue, type SettingsResponse } from "@/lib/api";
import type { SettingsPaneId } from "@/screens/settings/panes";

/* One Nix literal per option, and the rules for reading and writing it.
 *
 * The Advanced pane (screens/settings/pane-advanced.tsx) edits the lines of
 * modules/overrides.nix that the thirteen-key form does not own. Each of those
 * lines is `losos.<name> = <literal>;`, and the literal is what this module
 * deals in: the pane's draft holds the literal as a string, the editors turn
 * it into a switch, a number field or a list and back, and `fits` says
 * whether it is a value of the option's kind before Apply is armed.
 *
 * `fits` mirrors lososd's gate (backend/src/options.rs, `fits`): the same
 * shapes, the same bounds, so a value this file accepts is one the box
 * accepts, and a rejection is reported here, by the field, rather than as a
 * 400 after the button was pressed. The one rule stricter than a kind's own
 * shape is the ban on `${`: the file is evaluated by nixos-rebuild as root,
 * and `"${builtins.readFile "/var/secrets/…"}"` is a string by the parser's
 * lights. api.ts's nixString escapes it, and lososd refuses it escaped or
 * not, so the field refuses it first.
 */

/** Why a literal does not fit, as a message key and its variables. */
export interface Misfit {
  key:
    | "advanced.fit.bool"
    | "advanced.fit.int"
    | "advanced.fit.between"
    | "advanced.fit.atLeast"
    | "advanced.fit.atMost"
    | "advanced.fit.float"
    | "advanced.fit.string"
    | "advanced.fit.oneOf"
    | "advanced.fit.list"
    | "advanced.fit.interpolation"
    | "advanced.fit.opaque"
    | "advanced.fit.stray";
  vars?: Record<string, string | number>;
}

/** Whether `raw`, one Nix literal, is a value of the editor's kind. */
export function fits(editor: OptionEditor, raw: string): Misfit | null {
  if (raw.includes("${")) return { key: "advanced.fit.interpolation" };
  switch (editor.kind) {
    case "bool":
      return raw === "true" || raw === "false" ? null : { key: "advanced.fit.bool" };
    case "int": {
      if (!/^-?\d+$/.test(raw)) return { key: "advanced.fit.int" };
      const n = Number(raw);
      const { min, max } = editor;
      if ((min !== undefined && n < min) || (max !== undefined && n > max)) {
        if (min !== undefined && max !== undefined) {
          return { key: "advanced.fit.between", vars: { min, max } };
        }
        if (min !== undefined) return { key: "advanced.fit.atLeast", vars: { min } };
        return { key: "advanced.fit.atMost", vars: { max: max ?? 0 } };
      }
      return null;
    }
    case "float":
      // Nix's isFloat is false for `1`: the literal must carry a point.
      return /^-?\d+\.\d+$/.test(raw) ? null : { key: "advanced.fit.float" };
    case "str":
      return nixUnquote(raw) === null ? { key: "advanced.fit.string" } : null;
    case "enum": {
      const s = nixUnquote(raw);
      if (s === null) return { key: "advanced.fit.string" };
      return editor.values.includes(s)
        ? null
        : { key: "advanced.fit.oneOf", vars: { values: editor.values.join(", ") } };
    }
    case "list":
      return nixStringList(raw) === null ? { key: "advanced.fit.list" } : null;
    case "nullable":
      return raw === "null" ? null : fits(editor.inner, raw);
    case "opaque":
      return { key: "advanced.fit.opaque" };
    default: {
      const exhaustive: never = editor;
      return exhaustive;
    }
  }
}

/** The string inside one double-quoted Nix literal, or null when `raw` is
 *  not exactly one such literal. The inverse of api.ts's nixString. */
export function nixUnquote(raw: string): string | null {
  if (raw.length < 2 || !raw.startsWith('"') || !raw.endsWith('"')) return null;
  const inner = raw.slice(1, -1);
  let out = "";
  for (let i = 0; i < inner.length; i += 1) {
    const c = inner[i];
    if (c === "\\") {
      i += 1;
      const next = inner[i];
      if (next === undefined) return null;
      out += next === "n" ? "\n" : next === "t" ? "\t" : next === "r" ? "\r" : next;
    } else if (c === '"') {
      // An unescaped quote means `raw` was two strings, not one.
      return null;
    } else {
      out += c;
    }
  }
  return out;
}

/** The elements of one `[ "a" "b" ]` literal, or null for any other shape. */
export function nixStringList(raw: string): string[] | null {
  if (!raw.startsWith("[") || !raw.endsWith("]")) return null;
  const items: string[] = [];
  let rest = raw.slice(1, -1).trimStart();
  while (rest.length > 0) {
    if (!rest.startsWith('"')) return null;
    let i = 1;
    for (;;) {
      const c = rest[i];
      if (c === undefined) return null;
      if (c === "\\") i += 2;
      else if (c === '"') break;
      else i += 1;
    }
    const item = nixUnquote(rest.slice(0, i + 1));
    if (item === null) return null;
    items.push(item);
    const after = rest.slice(i + 1);
    if (after.length > 0 && !/^\s/.test(after)) return null;
    rest = after.trimStart();
  }
  return items;
}

/** One `[ "a" "b" ]` literal for a list of strings, on one line. */
export function nixList(items: readonly string[]): string {
  return items.length === 0 ? "[ ]" : `[ ${items.map(nixString).join(" ")} ]`;
}

/** The literal lososd would write for a value of the document's shape, or
 *  null when the value has no literal (a package, an attribute set). */
export function toLiteral(editor: OptionEditor, value: OptionValue): string | null {
  switch (editor.kind) {
    case "bool":
      return typeof value === "boolean" ? String(value) : null;
    case "int":
      return typeof value === "number" && Number.isInteger(value) ? String(value) : null;
    case "float":
      if (typeof value !== "number") return null;
      return Number.isInteger(value) ? value.toFixed(1) : String(value);
    case "str":
    case "enum":
      return typeof value === "string" ? nixString(value) : null;
    case "list":
      return Array.isArray(value) && value.every((v) => typeof v === "string")
        ? nixList(value as string[])
        : null;
    case "nullable":
      return value === null ? "null" : toLiteral(editor.inner, value);
    case "opaque":
      return null;
    default: {
      const exhaustive: never = editor;
      return exhaustive;
    }
  }
}

/* The thirteen options the settings form edits on its own panes, by their
 * Nix name. The Advanced pane shows each one with its value and a link to
 * the pane that owns it, rather than a second editor that could disagree
 * with the first. */
export interface OwnedOption {
  key: keyof SettingsResponse;
  pane: SettingsPaneId;
}

export const OWNED: Readonly<Record<string, OwnedOption>> = {
  sharingMyStorage: { key: "sharingMyStorage", pane: "market" },
  sharingLocally: { key: "sharingLocally", pane: "mesh" },
  hostName: { key: "hostName", pane: "network" },
  "gpu.enable": { key: "gpuEnable", pane: "hardware" },
  "edgeGateway.tunnel.enable": { key: "proxyEnable", pane: "network" },
  "cluster.enable": { key: "clusterEnable", pane: "mesh" },
  "cluster.shareCompute": { key: "shareCompute", pane: "mesh" },
  "cluster.computeWindow.start": { key: "computeWindowStart", pane: "mesh" },
  "cluster.computeWindow.end": { key: "computeWindowEnd", pane: "mesh" },
  "hardening.apparmor": { key: "hardeningApparmor", pane: "security" },
  "hardening.malloc": { key: "hardeningMalloc", pane: "security" },
  "hardening.nosmt": { key: "hardeningNosmt", pane: "security" },
  "hardening.usbguard": { key: "hardeningUsbguard", pane: "security" },
};

/* Whether the Features pane (screens/settings/pane-features.tsx) draws the
 * editor for an option, so the Advanced pane links there rather than
 * drawing a second one.
 *
 * The pane is a view over the option document, not a list of names: it
 * owns every bool `losos.<name>.enable` the box declares that no other
 * pane owns, less the ones the document holds back — read-only (the
 * installer's), dangerous (the Advanced pane asks about those), and hidden
 * (declared `visible = false`). A new enable option in modules/options.nix
 * therefore lands on the Features pane on the next update without anyone
 * listing it, and an option another pane explains (the Market pane's
 * lending switch, the Network pane's Tor) stays where it is.
 *
 * A row's text is a catalogue override under panes.features.<the name
 * without .enable>.* when one exists, else the name and the description
 * the module declares — the same shape the Credentials page's optional
 * name catalogue takes (pane-credentials-words.ts). */
export function featurePaneOwns(
  option: Pick<OptionDoc, "name" | "editor" | "readOnly" | "danger" | "hidden">,
): boolean {
  return (
    option.name.endsWith(".enable") &&
    option.editor.kind === "bool" &&
    !option.readOnly &&
    !option.danger &&
    option.hidden !== true &&
    OWNED[option.name] === undefined &&
    ON_PANE[option.name] === undefined
  );
}

/* Options another pane draws an editor for, though they are lines of
 * overrides.nix like any the Advanced pane edits (form.extra, not one of the
 * thirteen fields). The Advanced pane shows each with its value and a link to
 * that pane, so there is one place to change it. */
export const ON_PANE: Readonly<Record<string, SettingsPaneId>> = {
  "cloud.trashDays": "apps",
  "repos.site.requireSignIn": "apps",
  "repos.site.defaultPrivate": "apps",
  "repos.site.pushCreate": "apps",
  "inference.lend.enable": "market",
  "inference.lend.memoryMiB": "market",
  "cloud.windows.enable": "network",
  "hidden.tor.enable": "network",
  "hidden.i2p.enable": "network",
  "updates.channel": "history",
  "ai.disable": "ai",
  "ai.office.enable": "ai",
  "ai.review.enable": "ai",
  "ai.issues.enable": "ai",
  "assistant.enable": "ai",
  "builder.enable": "ai",
  "tag.enable": "ai",
  "calls.agent.enable": "ai",
  "cloud.photos.faces": "ai",
};
