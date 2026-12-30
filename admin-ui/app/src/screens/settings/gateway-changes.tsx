import * as React from "react";
import { Button } from "@/components/ui/button";
import { edgeChanges } from "@/graph/box/edge";
import type { EdgeChange } from "@/graph/box/edge-types";
import { intlTag, type t as translate } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { titleOf } from "@/manage/fleet/titles";
import { absentOrFailed, partRead, usePartRead, type Failed } from "./box-read";
import { Group, PaneSection, Row, RowText } from "./rows";

type ChangesState = { kind: "ready"; changes: EdgeChange[] } | { kind: "unavailable" } | Failed;

enum Shown {
  AtFirst = 5,
}

export const changesRead = partRead<ChangesState>("edge-changes", {
  ask: async () => ({ kind: "ready", changes: (await edgeChanges()).changes }),
  refused: absentOrFailed,
});

function what(t: typeof translate, change: EdgeChange): string {
  if (change.kind !== "option") {
    const route = change.route ?? "";
    return change.outcome === "ok" ? route : t("managed.changes.refused", { route });
  }
  const option = change.name ?? "";
  const title = titleOf(option);
  const name = title === null ? option : t(title);
  const value = change.value ?? null;
  return value === null ? t("managed.changes.default", { name }) : t("managed.changes.set", { name, value });
}

function who(t: typeof translate, by: string | null | undefined): string {
  if (by === null || by === undefined) return t("managed.changes.unknown");
  return by === "manage-key" ? t("managed.changes.key") : by;
}

/** What the gateway changed on this box, and which of its admins did it. */
export function GatewayChanges() {
  const t = useT();
  const { state } = usePartRead(changesRead);
  const [all, setAll] = React.useState(false);
  if (state?.kind !== "ready" || !state.changes?.length) return null;
  const format = new Intl.DateTimeFormat(intlTag(), { dateStyle: "medium", timeStyle: "short" });
  const rows = all ? state.changes : state.changes.slice(0, Shown.AtFirst);
  const more = rows.length < state.changes.length;
  return (
    <PaneSection title={t("managed.changes.title")} hint={t("managed.changes.hint")} data-testid="gateway-changes">
      <Group>
        {rows.map((change, place) => (
          <Row key={`${change.at} ${place}`} last={!more && place === rows.length - 1}>
            <RowText
              title={what(t, change)}
              detail={t("managed.changes.by", { who: who(t, change.by), when: format.format(change.at * 1000) })}
            />
          </Row>
        ))}
        {more && (
          <Row last>
            <Button size="sm" variant="ghost" onClick={() => setAll(true)}>
              {t("managed.changes.more")}
            </Button>
          </Row>
        )}
      </Group>
    </PaneSection>
  );
}
