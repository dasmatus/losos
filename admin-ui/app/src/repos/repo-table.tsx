import { Link } from "react-router-dom";
import { Explained } from "@/components/hint";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import type { Repo } from "./api";
import { when, whenFull } from "./format";
import { VisibilityBadge } from "./parts";
import { gp } from "./paths";
import { useFaces, useMe } from "./store";

/** Repositories by name, the last changed first. Someone else's carries
 *  their name in front. */
export function RepoTable({ repos }: { repos: readonly Repo[] }) {
  const t = useT();
  const me = useMe();
  const faces = useFaces();
  const list = [...repos].sort((a, b) => b.updated.localeCompare(a.updated));
  return (
    <Table data-repos>
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead>{t("git.repos.col.name")}</TableHead>
          <TableHead className="max-sm:hidden">{t("git.repos.col.updated")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {list.map((r) => (
          <TableRow key={r.id}>
            <TableCell>
              <span className="flex min-w-0 items-center gap-2">
                <Explained text={r.description} focusable={false}>
                  <span className="min-w-0 truncate">
                    <Link to={gp(`/${r.owner.login}/${r.name}`)} className="font-medium text-ink hover:underline">
                      {me !== null && r.owner.login === me.login ? r.name : `${faces(r.owner.login).name}/${r.name}`}
                    </Link>
                  </span>
                </Explained>
                <VisibilityBadge visibility={r.visibility} compact />
              </span>
            </TableCell>
            <TableCell className="whitespace-nowrap text-ink max-sm:hidden" title={whenFull(r.updated)}>
              {when(r.updated)}
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
