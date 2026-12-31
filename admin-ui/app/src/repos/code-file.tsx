import * as React from "react";
import { CodeBlock, CodeBlockContent, CodeBlockLine } from "@/components/ui/code-block";
import { formatBytes } from "@/lib/apps";
import { useT } from "@/lib/i18n-react";
import type { File, Repo } from "./api";
import { Markdown } from "./markdown";
import { ask } from "./questions";
import { usePlace } from "./use-place";
import { useRead } from "./use-read";

/* The text of one file: the README below a folder, or a file by itself. */

export function Readme({ repo, at }: { repo: Repo; at: string }) {
  const readme = useRead(ask.readme(repo.owner.login, repo.name, at)).data;
  const place = usePlace(repo, readme, at);
  if (typeof readme?.text !== "string") return null;
  return (
    <section className="rounded-card border border-line bg-surface" data-readme>
      <header className="border-b border-line px-4 py-2.5 text-[13px] font-medium">{readme.name}</header>
      <Markdown source={readme.text} place={place} className="px-5 py-4" />
    </section>
  );
}

export function FileView({ repo, file, at }: { repo: Repo; file: File; at: string }) {
  const t = useT();
  const place = usePlace(repo, file, at);
  const markdown = /\.(md|markdown)$/iu.test(file.name);
  const lines = React.useMemo(() => {
    const text = file.text ?? "";
    const split = text.split("\n");
    if (split.length > 1 && split[split.length - 1] === "") split.pop();
    return split;
  }, [file.text]);
  return (
    <section className="overflow-hidden rounded-card border border-line bg-surface" data-file>
      <header className="flex flex-wrap items-center gap-3 border-b border-line px-4 py-2.5 text-[13px]">
        <span className="font-medium">{file.name}</span>
        <span className="text-ink">
          {file.binary ? formatBytes(file.size) : t("git.code.lines", { count: lines.length, size: formatBytes(file.size) })}
        </span>
      </header>
      {file.binary ? (
        <p className="px-4 py-6 text-center text-[13px] text-ink">{t("git.code.binary")}</p>
      ) : markdown ? (
        <Markdown source={file.text ?? ""} place={place} className="px-5 py-4" />
      ) : (
        <CodeBlock size="sm" className="rounded-none border-0 ring-0 [--radius-card:0]">
          <CodeBlockContent lineNumbers className="py-2 text-[12.5px] leading-[1.6] [--code-line-px:0.75rem]">
            {lines.map((l, i) => (
              <CodeBlockLine key={i} id={`L${i + 1}`} className="scroll-mt-24">
                {l}
              </CodeBlockLine>
            ))}
          </CodeBlockContent>
        </CodeBlock>
      )}
      {file.truncated && <p className="border-t border-line px-4 py-2 text-[12px] text-ink">{t("git.code.truncated")}</p>}
    </section>
  );
}
