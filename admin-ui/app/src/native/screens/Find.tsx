import * as React from "react";

import { Rich, useT } from "@/lib/i18n-react";
import { called, type Known } from "../boxes";
import { Action, Actions, type Choice, Name, Pick, Say } from "../kit";
import { Going } from "./Going";

/** The boxes the app knows: the likeliest in the sentence, the rest in the
 *  list its name opens. */
export function Find({
  boxes,
  choices,
  asking,
  onOpen,
  onOther,
}: {
  boxes: Known[];
  /** The boxes again, and the edge that stands for others. */
  choices: Choice[];
  asking: string | null;
  onOpen: (url: string) => void;
  onOther: () => void;
}) {
  const t = useT();
  const [picked, setPicked] = React.useState<string | null>(null);
  const box = boxes.find((known) => known.url === (asking ?? picked)) ?? boxes[0];
  if (box === undefined) return null;
  const heard = box.version === null ? t("native.connect.foundPlain") : t("native.connect.found", { version: box.version });
  const name =
    choices.length === 1 ? (
      <Name hint={box.saved ? t("native.connect.saved") : heard}>{called(box.url)}</Name>
    ) : (
      <Pick
        className="first-name"
        label={t("native.connect.which")}
        value={box.url}
        choices={choices}
        disabled={asking !== null}
        onPick={(url) => (boxes.some((known) => known.url === url) ? setPicked(url) : onOpen(url))}
      >
        {called(box.url)}
      </Pick>
    );
  return (
    <section aria-label={t("native.connect.title")}>
      <Say>
        <Rich k="native.connect.take" vars={{ name }} />
      </Say>
      <Actions>
        <Action primary disabled={asking !== null} onClick={() => onOpen(box.url)}>
          <Going on={asking !== null}>{t("native.connect.go")}</Going>
        </Action>
        <Action disabled={asking !== null} onClick={onOther}>
          {t("native.connect.other")}
        </Action>
      </Actions>
    </section>
  );
}
