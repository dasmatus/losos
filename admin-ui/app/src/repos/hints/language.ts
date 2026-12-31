/* Which language server reads a file. The server's name is the one it has in
 * Mason's registry (backend/plugins/mason/src/server.rs), the language's the
 * one in the address of the code (backend/code-hints-core/src/wanted.rs). */

export type Language = "rust" | "script" | "python";

export function languageOfCode(path: string): Language | null {
  if (path.endsWith(".rs")) return "rust";
  if (/\.(?:[cm]?[jt]s|[jt]sx)$/u.test(path)) return "script";
  return /\.pyi?$/u.test(path) ? "python" : null;
}

export function serverFor(language: Language): string {
  switch (language) {
    case "rust":
      return "rust-analyzer";
    case "script":
      return "typescript-language-server";
    case "python":
      return "basedpyright";
  }
}
