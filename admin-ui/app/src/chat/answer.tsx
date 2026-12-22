import * as React from "react";
import { type Answer, tellPage } from "@/calls/answer-link";
import { Spinner } from "@/components/ui/spinner";
import { Toaster } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { callSettled, CallsProvider, useCalls } from "./calls";
import { type Signed, session } from "./session";

/* A call answered on a page that is not LosOS Chat's, in a frame over that
 * page (calls/answer-frame.tsx). It signs in to chat as any chat page does,
 * joins the one call its address names, and tells the page when that call is
 * over and when the room knows. */
export function AnswerPage({ answer }: { answer: Answer }) {
  const t = useT();
  const [signed, setSigned] = React.useState<Signed | null>(null);
  const joined = React.useRef(false);

  const failed = React.useCallback((detail: string) => {
    tellPage({ answer: "failed", detail });
    if (!joined.current) tellPage({ answer: "done" });
  }, []);

  React.useEffect(() => {
    session().then(setSigned, (error: unknown) => failed(error instanceof Error ? error.message : String(error)));
  }, [failed]);

  return (
    <>
      <div className="fixed inset-0 grid place-items-center bg-ground text-muted" data-answering="">
        <p className="flex items-center gap-2 text-[13.5px]">
          <Spinner size={16} />
          {t("calls.connecting")}
        </p>
      </div>
      {signed !== null ? (
        <CallsProvider client={signed.client} onFail={failed}>
          <Joined answer={answer} signed={signed} joined={joined} onFail={failed} />
        </CallsProvider>
      ) : null}
      <Toaster />
    </>
  );
}

function Joined({
  answer,
  signed,
  joined,
  onFail,
}: {
  answer: Answer;
  signed: Signed;
  joined: React.RefObject<boolean>;
  onFail: (detail: string) => void;
}) {
  const t = useT();
  const { active, join } = useCalls();
  const asked = React.useRef(false);

  React.useEffect(() => {
    if (asked.current) return;
    asked.current = true;
    if (signed.client.getRoom(answer.room) === null) onFail(t("calls.ended"));
    else join(answer.room, answer.call, answer.video);
  }, [answer, join, onFail, signed, t]);

  React.useEffect(() => {
    if (active !== null) {
      joined.current = true;
      // Leaving the page hangs up, so the browser asks first.
      const hold = (event: BeforeUnloadEvent): void => event.preventDefault();
      window.addEventListener("beforeunload", hold);
      return () => window.removeEventListener("beforeunload", hold);
    }
    if (!joined.current) return;
    tellPage({ answer: "over" });
    void callSettled().then(() => {
      signed.client.stopClient();
      tellPage({ answer: "done" });
    });
  }, [active, joined, signed]);

  return null;
}
