import * as React from "react";
import { Link, useMatch, useNavigate, useSearchParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import {
  CodeBlock,
  CodeBlockContent,
  CodeBlockLine,
} from "@/components/ui/code-block";
import { Table, TableBody, TableCell, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { formatBytes } from "@/lib/apps";
import type { Dir, File, Repo, TreeEntry } from "./api";
import { EmptyRepo } from "./empty-repo";
import { Markdown } from "./markdown";
import { BranchPicker, ErrorAlert, NotFound, RepoHeader, WithRepo } from "./parts";
import { ask } from "./questions";
import { notFound } from "./store";
import { useRead, useReadCard } from "./use-read";
import { gp, REPOS_BASE } from "./paths";
import { ArrowRight, File as FileIcon, Folder, GitPullRequest, Link as LinkIcon } from "@keyline-icons/react";

/* A repository's code at a branch: a folder's entries and its README, or
 * one file with its line numbers. The branch rides in `?ref=`, so a branch
 * name with slashes in it never mixes with the path. */

export function CodeView({ file = false }: { file?: boolean }) {
  /* The path inside the tree/blob. A parent `/repos/*` route also exposes a
   * `*` param, so match this route explicitly instead of reading `*`. */
  const treeMatch = useMatch(`${REPOS_BASE}/:owner/:repo/tree/*`);
  const blobMatch = useMatch(`${REPOS_BASE}/:owner/:repo/blob/*`);
  const rest = ((file ? blobMatch : treeMatch)?.params["*"] ?? "").replace(/^\/+|\/+$/gu, "");
  return <WithRepo>{(repo) => <Code repo={repo} path={rest} file={file} />}</WithRepo>;
}

function Code({ repo, path, file }: { repo: Repo; path: string; file: boolean }) {
  const t = useT();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const asked = params.get("ref") ?? "";
  const ref = asked === "" ? repo.default_branch : asked;
  const o = repo.owner.login;
  const base = `/${o}/${repo.name}`;
  const branches = useRead(ask.branches(o, repo.name));
  const entry = useRead(ask.contents(o, repo.name, path, asked));
  useReadCard(ask.markdown());
  const refQuery = ref === repo.default_branch ? "" : `?ref=${encodeURIComponent(ref)}`;
  const link = (p: string, dir: boolean) => gp(`${base}/${dir ? "tree" : "blob"}/${p}${refQuery}`);
  const parts = path === "" ? [] : path.split("/");

  return (
    <div className="flex flex-col gap-4">
      <RepoHeader repo={repo} />
      {repo.empty ? (
        <EmptyRepo repo={repo} />
      ) : (
        <>
          <div className="flex flex-wrap items-center gap-3">
            <BranchPicker
              branches={branches.data ?? []}
              value={ref}
              label={t("git.code.branch")}
              onChange={(b) => navigate(gp(`${base}/${file ? "blob" : "tree"}/${path}${b === repo.default_branch ? "" : `?ref=${encodeURIComponent(b)}`}`))}
            />
            <nav aria-label={t("git.code.path")} className="flex min-w-0 flex-wrap items-center gap-1 text-[13.5px]">
              <Link to={gp(`${base}${refQuery}`)} className={cn("text-ink hover:underline", parts.length === 0 && "font-medium")}>
                {repo.name}
              </Link>
              {parts.map((part, i) => (
                <React.Fragment key={i}>
                  <KeylineIcon icon={ArrowRight} size={12} strokeWidth={1.5} color="currentColor" className="text-faint" aria-hidden="true" />
                  {i === parts.length - 1 ? (
                    <span className="font-medium text-ink">{part}</span>
                  ) : (
                    <Link to={link(parts.slice(0, i + 1).join("/"), true)} className="text-ink hover:underline">
                      {part}
                    </Link>
                  )}
                </React.Fragment>
              ))}
            </nav>
            {repo.permissions.push && branches.data?.some((b) => b.name === ref && !b.default) === true && (
              <Button
                size="sm"
                variant="secondary"
                className="ml-auto"
                onClick={() => navigate(gp(`${base}/compare?base=${encodeURIComponent(repo.default_branch)}&head=${encodeURIComponent(ref)}`))}
              >
                <KeylineIcon icon={GitPullRequest} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                {t("git.code.openPull")}
              </Button>
            )}
          </div>
          {notFound(entry.error) ? (
            <NotFound />
          ) : entry.data === null ? (
            <ErrorAlert error={entry.error} />
          ) : entry.data.type === "dir" ? (
            <>
              <Entries dir={entry.data} link={link} />
              {path === "" && <Readme repo={repo} at={asked} />}
            </>
          ) : (
            <FileView file={entry.data} />
          )}
        </>
      )}
    </div>
  );
}

function Readme({ repo, at }: { repo: Repo; at: string }) {
  const readme = useRead(ask.readme(repo.owner.login, repo.name, at)).data;
  if (typeof readme?.text !== "string") return null;
  return (
    <section className="rounded-card border border-line bg-surface" data-readme>
      <header className="border-b border-line px-4 py-2.5 text-[13px] font-medium">{readme.name}</header>
      <Markdown source={readme.text} className="px-5 py-4" />
    </section>
  );
}

function Entries({ dir, link }: { dir: Dir; link: (path: string, dir: boolean) => string }) {
  const t = useT();
  const sorted = [...dir.entries].sort((a, b) => {
    const rank = (e: TreeEntry) => (e.type === "dir" ? 0 : 1);
    return rank(a) - rank(b) || a.name.localeCompare(b.name);
  });
  if (sorted.length === 0) {
    return <p className="text-[13px] text-ink">{t("git.code.emptyFolder")}</p>;
  }
  return (
    <Table data-tree>
      <TableBody>
        {sorted.map((e) => {
          const isDir = e.type === "dir";
          const icon = isDir ? Folder : e.type === "symlink" ? LinkIcon : FileIcon;
          return (
            <TableRow key={e.path}>
              <TableCell>
                <span className="flex min-w-0 items-center gap-2.5">
                  <KeylineIcon icon={icon} size={16} strokeWidth={1.5} color="currentColor" className={isDir ? "text-accent" : "text-muted"} aria-hidden="true" />
                  {e.type === "submodule" ? (
                    <span className="truncate text-ink">{e.name}</span>
                  ) : (
                    <Link to={link(e.path, isDir)} className="truncate text-ink hover:underline">
                      {e.name}
                    </Link>
                  )}
                </span>
              </TableCell>
              <TableCell className="w-0 text-right whitespace-nowrap text-ink max-sm:hidden">
                {e.size === null ? "" : formatBytes(e.size)}
              </TableCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}

function FileView({ file }: { file: File }) {
  const t = useT();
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
        <Markdown source={file.text ?? ""} className="px-5 py-4" />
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
