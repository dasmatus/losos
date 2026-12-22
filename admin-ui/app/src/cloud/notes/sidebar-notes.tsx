import * as React from "react";
import { BookOpen, Tag, Workflow } from "@keyline-icons/react";
import { Chevron } from "@/components/sidebar-glyph";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { SidebarMenuBadge, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem } from "@/components/ui/sidebar";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useSiteLink } from "@/lib/site";
import { buildTree, useUnfolded } from "@/notes/tree";
import type { Vault } from "@/notes/vault";
import { notesAddress, type NotesPart } from "./address";
import { SidebarFolder } from "./sidebar-folder";
import { isDefaultVault, listVault, useVaultRoot, useVaultState } from "./vault-store";

/* What Notes unfolds to in the sidebar: the open vault's graph, its tags,
 * and its folders and notes. */

export default function SidebarNotes({ pathname, search, here }: { pathname: string; search: string; here: boolean }) {
  const t = useT();
  const root = useVaultRoot(pathname, search);
  const { vault } = useVaultState(root);
  const [asked, setAsked] = React.useState(false);
  // The Notes page lists its vault itself, and again every few seconds.
  React.useEffect(() => {
    if (here) return;
    const controller = new AbortController();
    void listVault(root, controller.signal).then(() => {
      if (!controller.signal.aborted) setAsked(true);
    });
    return () => controller.abort();
  }, [root, here]);

  if (vault !== null && vault.byPath.size > 0) return <VaultRows root={root} vault={vault} search={here ? search : ""} />;
  if (vault === null && !asked) return null;
  return <p className="ml-[18px] border-l border-line py-1 pl-4 text-[13px] text-muted">{t("notes.empty.title")}</p>;
}

function VaultRows({ root, vault, search }: { root: string; vault: Vault; search: string }) {
  const t = useT();
  const params = new URLSearchParams(search);
  const tag = params.get("tag");
  const graph = tag === null && params.get("view") === "graph";
  const note = tag === null && !graph ? params.get("note") : null;
  const tree = React.useMemo(() => buildTree(vault), [vault]);
  const folds = useUnfolded(note);
  return (
    <SidebarMenuSub className="max-h-[50dvh] overflow-x-hidden overflow-y-auto" data-vault-tree>
      {!isDefaultVault(root) && <PartRow root={root} part={{}} icon={BookOpen} label={vault.index.name} />}
      <PartRow root={root} part={{ view: "graph" }} icon={Workflow} label={t("notes.graph.title")} active={graph} data-graph-button />
      {vault.tags.size > 0 && <Tags root={root} vault={vault} current={tag} />}
      <SidebarFolder root={root} folder={tree} current={note} folds={folds} />
    </SidebarMenuSub>
  );
}

function PartRow({
  root,
  part,
  icon,
  label,
  active = false,
  ...props
}: {
  root: string;
  part: NotesPart;
  icon: IconComponent;
  label: string;
  active?: boolean;
  "data-graph-button"?: boolean;
}) {
  const link = useSiteLink();
  return (
    <SidebarMenuSubItem>
      <SidebarMenuSubButton isActive={active} render={link(notesAddress(root, part), { "aria-current": active ? "page" : undefined, ...props })}>
        <KeylineIcon icon={icon} size={14} strokeWidth={1.5} color="currentColor" className="shrink-0" aria-hidden="true" />
        <span className="truncate">{label}</span>
      </SidebarMenuSubButton>
    </SidebarMenuSubItem>
  );
}

function Tags({ root, vault, current }: { root: string; vault: Vault; current: string | null }) {
  const t = useT();
  const link = useSiteLink();
  const [open, setOpen] = React.useState(current !== null);
  React.useEffect(() => {
    if (current !== null) setOpen(true);
  }, [current]);
  return (
    <SidebarMenuSubItem>
      <Collapsible open={open} onOpenChange={(next) => setOpen(next)}>
        <CollapsibleTrigger render={<SidebarMenuSubButton data-tags-fold />}>
          <KeylineIcon icon={Tag} size={14} strokeWidth={1.5} color="currentColor" className="shrink-0" aria-hidden="true" />
          <span className="truncate">{t("notes.tags")}</span>
          <span className="ml-auto flex text-muted">
            <Chevron />
          </span>
        </CollapsibleTrigger>
        <CollapsibleContent>
          <SidebarMenuSub className="ml-3.5 pl-1.5">
            {vault.tagCounts().map(({ tag, count }) => {
              const active = tag.toLowerCase() === current?.toLowerCase();
              return (
                <SidebarMenuSubItem key={tag}>
                  <SidebarMenuSubButton
                    isActive={active}
                    render={link(notesAddress(root, { tag }), { "aria-current": active ? "page" : undefined, "data-tag-row": tag })}
                  >
                    <span className="truncate">#{tag}</span>
                    <SidebarMenuBadge>{count}</SidebarMenuBadge>
                  </SidebarMenuSubButton>
                </SidebarMenuSubItem>
              );
            })}
          </SidebarMenuSub>
        </CollapsibleContent>
      </Collapsible>
    </SidebarMenuSubItem>
  );
}
