/* Where a document's template comes from: `template:` in its front matter
 * names a built-in look (templates.ts) or a .tmplt/.tmpltx in LosOS Cloud,
 * by a path from the document's folder or from the top. Only the
 * template's front matter is used, and a template naming a built-in look
 * gets that look under its own keys; it cannot name another file. An
 * older .tmplt that names nothing keeps the look templates always had. */

import { cloud, nameOf, parentOf } from "../../api";
import type { Kind } from "./new";
import { properties } from "./page";
import { merged, setsLook, templateOf } from "./setup";
import { builtIn } from "./templates";

type Props = Record<string, unknown>;

/** A template path as the document's folder reads it. */
export function templatePath(folder: string, name: string): string {
  if (name.startsWith("/")) return name.replace(/^\/+/, "");
  const parts: string[] = folder === "" ? [] : folder.split("/");
  for (const part of name.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== "." && part !== "") parts.push(part);
  }
  return parts.join("/");
}

/** The front matter at the head of a document's text, as properties. */
export function frontMatterOf(text: string): Props {
  const m = /^---\r?\n([\s\S]*?)\r?\n---\r?\n?/.exec(text);
  return m === null ? {} : properties(m[1] ?? "");
}

// A template's own keys over the built-in look it names, if any.
function resolved(own: Props): Props {
  const id = templateOf(own);
  const look = id === null ? null : builtIn(id);
  const { template: _, ...rest } = own;
  return look === null ? rest : merged(look, rest);
}

async function fetchTemplate(path: string, signal: AbortSignal): Promise<Props> {
  if (!/\.tmpltx?$/i.test(path)) return {};
  const { entries } = await cloud.list(parentOf(path), signal);
  const entry = entries.find((e) => !e.dir && e.name === nameOf(path));
  if (entry === undefined) return {};
  const res = await fetch(`/cloud/api/office/template/${entry.id}`, { credentials: "same-origin", signal });
  if (!res.ok) return {};
  return resolved(frontMatterOf(await res.text()));
}

/** The front matter a document's look starts from, before its own. */
export async function templateBase(own: Props, kind: Kind, folder: string, signal: AbortSignal): Promise<Props> {
  const name = templateOf(own);
  if (name === null) return kind === "tmplt" && !setsLook(own) ? (builtIn("stn-01-6910") ?? {}) : {};
  const look = builtIn(name);
  if (look !== null) return look;
  try {
    return await fetchTemplate(templatePath(folder, name), signal);
  } catch {
    return {};
  }
}

// Top-level front matter keys a new document leaves to its template, so
// the look follows the template when it changes.
function lookKey(key: string): boolean {
  return ["template", "page", "headings", "standard", "title"].includes(key);
}

/** The template's other top-level blocks of YAML (a letter's fields, its
 * language), as the new document's own. */
function ownBlocks(yaml: string): string {
  const kept: string[] = [];
  let keep = false;
  for (const line of yaml.split(/\r?\n/)) {
    const key = /^([A-Za-z_][\w-]*)\s*:/.exec(line);
    if (key !== null) keep = !lookKey(key[1] ?? "");
    if (keep && (key !== null || /^\s/.test(line))) kept.push(line);
  }
  return kept.map((l) => `${l}\n`).join("");
}

/** A new document's text from a template's: its front matter names the
 * template and keeps the template's keys that are not its look, and the
 * body is the template's own. */
export function fromTemplate(templateText: string, path: string): string {
  const m = /^---\r?\n([\s\S]*?)\r?\n---\r?\n?/.exec(templateText);
  const body = m === null ? templateText : templateText.slice(m[0].length);
  const rest = m === null ? "" : ownBlocks(m[1] ?? "");
  return `---\ntemplate: ${JSON.stringify("/" + path)}\n${rest}---\n\n${body.replace(/^\s+/, "")}`;
}
