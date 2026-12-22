import * as React from "react";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import { useT } from "@/lib/i18n-react";
import { GraphView } from "@/notes/graph";
import { DEFAULT_GRAPH, type GraphOptions, type Vault } from "@/notes/vault";
import { NotesHeader } from "./header";

/** One of the graph's switches, its name beside the track: the Switch is
 *  the track alone, and an outside label reaches its input by `id`. */
function GraphFlag({ name, label, on, onChange }: { name: string; label: string; on: boolean; onChange: (on: boolean) => void }) {
  const id = React.useId();
  return (
    <span className="inline-flex items-center gap-2">
      <Switch id={id} size="sm" isSelected={on} onChange={onChange} data-graph-option={name} />
      <label htmlFor={id} className="cursor-pointer text-[13px] whitespace-nowrap text-ink">
        {label}
      </label>
    </span>
  );
}

/** Every note of a vault and the links between them. */
export function VaultGraph({ vault, onNew, onOpen }: { vault: Vault; onNew: () => void; onOpen: (path: string) => void }) {
  const t = useT();
  const [options, setOptions] = React.useState<GraphOptions>(DEFAULT_GRAPH);
  const graph = React.useMemo(() => vault.graph(options), [vault, options]);
  const flag = (key: "tags" | "attachments" | "missing" | "orphans", label: string) => (
    <GraphFlag key={key} name={key} label={label} on={options[key]} onChange={(on) => setOptions((o) => ({ ...o, [key]: on }))} />
  );
  return (
    <div className="flex flex-col gap-4" data-vault-graph>
      <NotesHeader title={t("notes.graph.title")} onNew={onNew} />
      <p className="text-[13px] text-muted">{t("notes.graph.count", { notes: graph.nodes.length, links: graph.edges.length })}</p>
      <div className="flex flex-wrap items-center gap-x-5 gap-y-3">
        <Input
          type="search"
          value={options.filter}
          onChange={(event) => setOptions((o) => ({ ...o, filter: event.target.value }))}
          placeholder={t("notes.graph.filter")}
          aria-label={t("notes.graph.filter")}
          className="h-8 w-56 text-[13px]"
        />
        {flag("tags", t("notes.graph.tags"))}
        {flag("attachments", t("notes.graph.attachments"))}
        {flag("missing", t("notes.graph.missing"))}
        {flag("orphans", t("notes.graph.orphans"))}
      </div>
      <GraphView
        nodes={graph.nodes}
        edges={graph.edges}
        onOpen={(node) => {
          if (node.kind === "note" || node.kind === "canvas") onOpen(node.key);
        }}
        label={t("notes.graph.title")}
        className="h-[68dvh] min-h-96 rounded-card border border-hair bg-surface"
      />
    </div>
  );
}
