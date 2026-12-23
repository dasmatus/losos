import { ArrowRight, LayoutDashboard, StickyNote } from "@keyline-icons/react";
import { SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem } from "@/components/ui/sidebar";
import { KeylineIcon } from "@/lib/icon";
import { useSiteLink } from "@/lib/site";
import { cn } from "@/lib/utils";
import { isNote } from "@/notes/links";
import type { Folder } from "@/notes/tree";
import { displayName } from "@/notes/vault";
import { notesAddress } from "./address";

export interface Folds {
  open: ReadonlySet<string>;
  toggle: (path: string) => void;
}

/** Whether a folder has a note anywhere below it. One of pictures alone has
 *  nothing to open here. */
function holdsNotes(folder: Folder): boolean {
  return folder.notes.length > 0 || folder.folders.some(holdsNotes);
}

/** One folder's rows in the sidebar: its folders, then its notes. */
export function SidebarFolder({ root, folder, current, folds }: { root: string; folder: Folder; current: string | null; folds: Folds }) {
  const link = useSiteLink();
  return (
    <>
      {folder.folders.filter(holdsNotes).map((inner) => {
        const open = folds.open.has(inner.path);
        return (
          <SidebarMenuSubItem key={`d:${inner.path}`}>
            <SidebarMenuSubButton aria-expanded={open} title={inner.name} onClick={() => folds.toggle(inner.path)} data-tree-folder={inner.path}>
              <KeylineIcon
                icon={ArrowRight}
                size={14}
                strokeWidth={1.5}
                color="currentColor"
                className={cn("shrink-0 text-muted transition-transform duration-200", open && "rotate-90")}
                aria-hidden="true"
              />
              <span className="truncate">{inner.name}</span>
            </SidebarMenuSubButton>
            {open && (
              <SidebarMenuSub className="ml-3.5 pl-1.5">
                <SidebarFolder root={root} folder={inner} current={current} folds={folds} />
              </SidebarMenuSub>
            )}
          </SidebarMenuSubItem>
        );
      })}
      {folder.notes.map((note) => {
        const active = note.path === current;
        const name = displayName(note);
        return (
          <SidebarMenuSubItem key={`n:${note.path}`}>
            <SidebarMenuSubButton
              isActive={active}
              title={name}
              render={link(notesAddress(root, { note: note.path }), { "aria-current": active ? "page" : undefined, "data-tree-note": note.path })}
            >
              <KeylineIcon
                icon={isNote(note.path) ? StickyNote : LayoutDashboard}
                size={14}
                strokeWidth={1.5}
                color="currentColor"
                className="shrink-0"
                aria-hidden="true"
              />
              <span className="truncate">{name}</span>
            </SidebarMenuSubButton>
          </SidebarMenuSubItem>
        );
      })}
    </>
  );
}
