import { Link } from "react-router-dom";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import type { Commit, Repo } from "../api";
import { when } from "../format";
import { Sha } from "../parts";
import { commitAddress } from "./address";

/** Commits as rows; all of a row is the link to the commit's own page.
 *  `branch` is where they are listed, which that page can take back. */
export function CommitTable({ repo, branch, commits }: { repo: Repo; branch: string; commits: readonly Commit[] }) {
  const t = useT();
  return (
    <Table data-commits>
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead>{t("git.commits.col.subject")}</TableHead>
          <TableHead className="max-md:hidden">{t("git.commits.col.author")}</TableHead>
          <TableHead className="max-sm:hidden">{t("git.commits.col.date")}</TableHead>
          <TableHead className="w-0">{t("git.commits.col.id")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {commits.map((c) => (
          <TableRow key={c.sha} className="relative">
            <TableCell className="max-w-96 truncate font-medium text-ink">
              <Link
                to={commitAddress(repo, c.sha, branch)}
                className="outline-none after:absolute after:inset-0 hover:underline focus-visible:after:ring-2 focus-visible:after:ring-accent/40"
              >
                {c.subject}
              </Link>
            </TableCell>
            <TableCell className="whitespace-nowrap text-ink max-md:hidden">{c.author.name}</TableCell>
            <TableCell className="whitespace-nowrap text-ink max-sm:hidden">{when(c.date)}</TableCell>
            <TableCell>
              <Sha sha={c.sha} />
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
