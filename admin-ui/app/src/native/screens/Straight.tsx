import { Rich, useT } from "@/lib/i18n-react";
import { WaitCells } from "@/screens/wizard/parts";
import { called } from "../boxes";
import { Action, Actions, Name, Say } from "../kit";

/** The app on its way to the box opened last. A box that takes long to
 *  answer can be left for another until it has. */
export function Straight({ url, asking, onOther }: { url: string; asking: boolean; onOther: () => void }) {
  const t = useT();
  return (
    <section aria-label={t("native.enter.title")}>
      <div role="status">
        <Say>
          <Rich k="native.enter.signing" vars={{ name: <Name>{called(url)}</Name> }} />
        </Say>
        <div className="mt-6">
          <WaitCells />
        </div>
      </div>
      <Actions>
        <Action disabled={!asking} onClick={onOther}>
          {t("native.connect.other")}
        </Action>
      </Actions>
    </section>
  );
}
