import { Rich, useT } from "@/lib/i18n-react";
import { called, type Known } from "../boxes";
import { Action, Actions, Name, Say } from "../kit";
import { Going } from "./Going";

/** The boxes the app knows: the likeliest in the sentence, the rest beside
 *  the way on. */
export function Find({
  boxes,
  asking,
  onOpen,
  onOther,
}: {
  boxes: Known[];
  asking: string | null;
  onOpen: (url: string) => void;
  onOther: () => void;
}) {
  const t = useT();
  const likeliest = boxes[0];
  if (likeliest === undefined) return null;
  // The box being asked takes the place in the sentence.
  const box = boxes.find((known) => known.url === asking) ?? likeliest;
  const heard = box.version === null ? t("native.connect.foundPlain") : t("native.connect.found", { version: box.version });
  const name = <Name hint={box.saved ? t("native.connect.saved") : heard}>{called(box.url)}</Name>;
  return (
    <section aria-label={t("native.connect.title")}>
      <Say>
        <Rich k="native.connect.take" vars={{ name }} />
      </Say>
      <Actions>
        <Action primary disabled={asking !== null} onClick={() => onOpen(box.url)}>
          <Going on={asking !== null}>{t("native.connect.go")}</Going>
        </Action>
        {boxes
          .filter((other) => other.url !== box.url)
          .map((other) => (
            <Action key={other.url} disabled={asking !== null} onClick={() => onOpen(other.url)}>
              <span className="truncate">{called(other.url)}</span>
            </Action>
          ))}
        <Action disabled={asking !== null} onClick={onOther}>
          {t("native.connect.other")}
        </Action>
      </Actions>
    </section>
  );
}
