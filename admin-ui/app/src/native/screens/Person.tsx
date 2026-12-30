import * as React from "react";

import { Rich, useT } from "@/lib/i18n-react";
import { glue, words, type Edge } from "../glue";
import { Action, Actions, type Choice, NameField, Note, Pick, Say } from "../kit";
import { Going } from "./Going";

/** The edge in place of its boxes: the person says who they are, and the
 *  edge names the box. Only a box this app met is opened, and it goes the
 *  way of any other: its certificate, then LosOS Login. */
export function Person({
  edge,
  others,
  asking,
  onOpen,
  onOther,
}: {
  edge: Edge;
  /** Boxes here that are not the edge's. */
  others: Choice[];
  asking: boolean;
  onOpen: (url: string) => void;
  onOther: () => void;
}) {
  const t = useT();
  const [name, setName] = React.useState("");
  const [finding, setFinding] = React.useState(false);
  const [said, setSaid] = React.useState<string | null>(null);
  const going = finding || asking;

  const start = async (event: React.FormEvent) => {
    event.preventDefault();
    setSaid(null);
    setFinding(true);
    try {
      const box = await glue.edgeBox(edge.url, name.trim());
      if (box !== null && edge.boxes.includes(box)) onOpen(`https://${box}.local`);
      else setSaid(t("native.edge.none", { edge: edge.name }));
    } catch (refused) {
      setSaid(words(refused));
    }
    setFinding(false);
  };

  const field = (
    <NameField
      more={t("native.edge.detail", { edge: edge.name })}
      aria-label={t("native.edge.name")}
      placeholder={t("native.edge.name")}
      autoComplete="username"
      value={name}
      onChange={(event) => setName(event.currentTarget.value)}
    />
  );
  return (
    <form aria-label={t("native.connect.title")} onSubmit={(event) => void start(event)}>
      <Say>
        <Rich k="native.edge.me" vars={{ name: field }} />
      </Say>
      {said !== null && (
        <div role="alert">
          <Note tone="bad">{said}</Note>
        </div>
      )}
      <Actions>
        <Action primary type="submit" disabled={name.trim() === "" || going}>
          <Going on={going}>{t("native.edge.open")}</Going>
        </Action>
        {others.length > 0 && (
          <Pick className="first-choose" label={t("native.connect.which")} choices={others} disabled={going} onPick={onOpen}>
            {t("native.connect.which")}
          </Pick>
        )}
        <Action type="button" disabled={going} onClick={onOther}>
          {t("native.connect.other")}
        </Action>
      </Actions>
    </form>
  );
}
