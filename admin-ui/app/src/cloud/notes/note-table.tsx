import { Link } from "react-router-dom";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";
import { useT } from "@/lib/i18n-react";
import { folderOf } from "@/notes/links";
import { displayName, type VaultNote } from "@/notes/vault";
import { formatFull, formatWhen } from "../format";
import { noteHref } from "./api";

/** Notes as LosOS Repos lists repositories, the one changed last on top. */
export function NoteTable({ root, notes }: { root: string; notes: readonly VaultNote[] }) {
  const t = useT();
  const sorted = [...notes].sort((a, b) => b.mtime - a.mtime || a.path.localeCompare(b.path));
  return (
    <Table data-note-table>
      <TableHeader>
        <TableRow className="hover:bg-transparent">
          <TableHead>{t("notes.col.name")}</TableHead>
          <TableHead className="max-sm:hidden">{t("notes.col.folder")}</TableHead>
          <TableHead className="max-md:hidden">{t("notes.tags")}</TableHead>
          <TableHead className="max-sm:hidden">{t("notes.col.updated")}</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {sorted.map((note) => (
          <TableRow key={note.path} data-note-row={note.path}>
            <TableCell className="max-w-80 truncate">
              <Link to={noteHref(root, note.path)} className="font-medium text-ink hover:underline">
                {displayName(note)}
              </Link>
            </TableCell>
            <TableCell className="max-w-60 truncate text-muted max-sm:hidden">{folderOf(note.path)}</TableCell>
            <TableCell className="max-w-80 truncate text-muted max-md:hidden">{note.tags.map((tag) => `#${tag}`).join(" ")}</TableCell>
            <TableCell className="whitespace-nowrap text-muted max-sm:hidden" title={formatFull(note.mtime)}>
              {formatWhen(note.mtime)}
            </TableCell>
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
