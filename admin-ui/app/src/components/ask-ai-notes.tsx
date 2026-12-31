/* What stands under an answer of the box's AI (components/ask-ai.tsx): that
 * the material or the answer was cut, and the pages of the box's handbook
 * the model read, so the person can check it there. */

import * as React from "react";
import type { AssistantAsk } from "@/lib/assistant-api";
import { HANDBOOK_BASE } from "@/lib/handbook";
import { useT } from "@/lib/i18n-react";

export function AnswerNotes({ ask }: { ask: AssistantAsk }) {
  const t = useT();
  const pages = ask.state === "done" ? (ask.pages ?? []).filter((page) => page.href.startsWith(HANDBOOK_BASE)) : [];
  return (
    <>
      {ask.cut && <p className="text-[12px] text-ink">{t("together.ai.cut")}</p>}
      {ask.repeated === true && (
        <p className="text-[12px] text-ink" data-slot="ai-repeated">
          {t("together.ai.repeated")}
        </p>
      )}
      {pages.length > 0 && (
        <div className="text-[13px] text-ink" data-slot="ai-handbook">
          {t("together.ai.handbook")}
          <ul className="mt-1 flex flex-col gap-1">
            {pages.map((page) => (
              <li key={page.href}>
                {/* A new tab, so the answer and what was asked about stay. */}
                <a href={page.href} target="_blank" rel="noopener" className="text-accent underline-offset-2 hover:underline">
                  {page.title}
                </a>
              </li>
            ))}
          </ul>
        </div>
      )}
    </>
  );
}
