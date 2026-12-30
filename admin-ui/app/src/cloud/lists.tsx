import * as React from "react";
import { useSearchParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { explain } from "./dialogs";
import { EntryTable, SelectionBar } from "./entries";
import { list, type ListKind } from "./questions";
import { useRead } from "./reading";
import { ViewHeader } from "./view-header";
import { Clock, Search, Star } from "@keyline-icons/react";

const SHAPE: Record<ListKind, { title: MessageKey; summary: MessageKey; emptyTitle: MessageKey; emptyBody: MessageKey; icon: typeof Star }> = {
  recent: { title: "cloud.nav.recent", summary: "cloud.recent.emptyBody", emptyTitle: "cloud.recent.emptyTitle", emptyBody: "cloud.recent.emptyBody", icon: Clock },
  favorites: {
    title: "cloud.nav.favorites",
    summary: "cloud.favorites.emptyBody",
    emptyTitle: "cloud.favorites.emptyTitle",
    emptyBody: "cloud.favorites.emptyBody",
    icon: Star,
  },
  search: { title: "cloud.search.title", summary: "cloud.view.search", emptyTitle: "cloud.search.emptyTitle", emptyBody: "cloud.search.emptyBody", icon: Search },
};

/** A list that cuts across folders: Recent, Favorites, a search. */
export function ListView({ kind }: { kind: ListKind }) {
  const [params] = useSearchParams();
  const text = params.get("q") ?? "";
  // Another list starts with nothing picked.
  return <List key={`${kind} ${text}`} kind={kind} text={text} />;
}

function List({ kind, text }: { kind: ListKind; text: string }) {
  const t = useT();
  const { value: entries, error } = useRead(list(kind, text));
  const [selected, setSelected] = React.useState<Set<string>>(new Set());
  const shape = SHAPE[kind];
  const picked = (entries ?? []).filter((e) => selected.has(e.path));

  return (
    <div className="flex flex-col gap-4">
      <ViewHeader title={kind === "search" ? t("cloud.search.for", { text }) : t(shape.title)} summary={t(shape.summary)} />
      {picked.length > 0 && <SelectionBar entries={picked} folder="" onClear={() => setSelected(new Set())} />}
      {entries === null ? (
        <Alert variant="crit">
          <AlertDescription>{explain(error)}</AlertDescription>
        </Alert>
      ) : entries.length === 0 ? (
        <Empty className="min-h-72">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <KeylineIcon icon={shape.icon} size={22} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t(shape.emptyTitle)}</EmptyTitle>
            <EmptyDescription>{t(shape.emptyBody, { text })}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        <EntryTable entries={entries} selected={selected} onSelectedChange={setSelected} showFolder />
      )}
    </div>
  );
}
