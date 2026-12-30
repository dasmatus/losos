/* What the page asks of one changed file: its kind, its language, and which
 * of its sides there are to show. */

export interface FileDiff {
  filename: string;
  previous_filename: string | null;
  status: "added" | "modified" | "deleted" | "renamed" | "copied" | "changed";
  additions: number;
  deletions: number;
  binary: boolean;
  patch: string | null;
  too_large: boolean;
  /** False when only its name or its mode changed. */
  content_changed: boolean;
  mode_change: "executable" | "not_executable" | null;
}

function extension(path: string): string {
  const name = path.slice(path.lastIndexOf("/") + 1);
  return name.includes(".") ? name.slice(name.lastIndexOf(".") + 1).toLowerCase() : "";
}

/** Endings highlight.js does not know as a language's name of its own. */
const languages: Readonly<Record<string, string>> = {
  cc: "cpp", cjs: "javascript", conf: "ini", cts: "typescript", cxx: "cpp",
  desktop: "ini", h: "c", hpp: "cpp", htm: "xml", js: "javascript", jsonc: "json", jsx: "javascript",
  kt: "kotlin", kts: "kotlin", less: "css", mdx: "markdown", md: "markdown", mjs: "javascript", mk: "makefile",
  mts: "typescript", patch: "diff", plist: "xml", py: "python", rb: "ruby", rs: "rust", scss: "css",
  service: "ini", socket: "ini", timer: "ini", toml: "ini", ts: "typescript", tsx: "typescript", vue: "xml",
  webmanifest: "json", yml: "yaml", zsh: "bash", sh: "bash", cs: "csharp", svg: "xml", html: "xml",
};

/** The highlighter's name for the language of a file; "" for plain text. */
export function languageOf(path: string): string {
  const name = path.slice(path.lastIndexOf("/") + 1).toLowerCase();
  if (name === "cargo.lock" || name === ".gitconfig" || name === ".editorconfig") return "ini";
  if (name === "flake.lock" || name === "bun.lock") return "json";
  if (name === "makefile" || name === "justfile") return "makefile";
  if (name.startsWith("dockerfile") || name === "containerfile") return "dockerfile";
  if (name === ".envrc" || name === ".bashrc" || name === ".profile") return "bash";
  const ext = extension(path);
  return languages[ext] ?? ext;
}

/** A picture the box serves (`Picture::content_type` in forge-core). */
export function isPicture(path: string): boolean {
  return ["png", "jpg", "jpeg", "gif", "webp", "avif"].includes(extension(path));
}

export function oldName(file: FileDiff): string {
  return file.previous_filename ?? file.filename;
}

export function wasRenamed(file: FileDiff): boolean {
  return oldName(file) !== file.filename;
}
