import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockTitle,
} from "@/components/ui/code-block";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { SetUpHere } from "@/components/set-up-here";
import { useT } from "@/lib/i18n-react";
import type { Repo } from "./api";

/** A repository with nothing in it: how to push the first commit. */
export function EmptyRepo({ repo }: { repo: Repo }) {
  const t = useT();
  const commands = [
    `git remote add losos ${repo.clone_url}`,
    `git push -u losos ${repo.default_branch}`,
  ].join("\n");
  return (
    <Empty className="min-h-64">
      <EmptyHeader>
        <EmptyTitle>{t("git.code.emptyTitle")}</EmptyTitle>
        <EmptyDescription>{t("git.code.emptyBody")}</EmptyDescription>
      </EmptyHeader>
      <CodeBlock size="sm" className="w-full max-w-xl">
        <CodeBlockHeader>
          <CodeBlockTitle>shell</CodeBlockTitle>
          <CodeBlockActions>
            <CodeBlockCopyButton value={commands} size="icon-xs" className="[&_svg]:size-3.5" />
          </CodeBlockActions>
        </CodeBlockHeader>
        <CodeBlockContent className="font-mono text-[12.5px] leading-snug">{commands}</CodeBlockContent>
      </CodeBlock>
      <SetUpHere />
    </Empty>
  );
}
