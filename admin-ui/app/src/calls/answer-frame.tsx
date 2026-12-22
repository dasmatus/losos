import * as React from "react";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { type Answer, answerHref, newsFrom } from "./answer-link";

/** How long a frame whose call is over may take to tell the room. */
enum Linger {
  Ms = 8000,
}

/* The call over the page it was answered on: LosOS Chat's calls in a
 * document of their own under chat's policy (chat/answer.html), so nothing
 * on the page below is closed or reloaded. Once the call is over it is out
 * of sight at once, and gone when the room knows. */
export function AnswerFrame({ answer, onDone }: { answer: Answer; onDone: () => void }) {
  const t = useT();
  const frame = React.useRef<HTMLIFrameElement>(null);
  const [over, setOver] = React.useState(false);
  const done = React.useRef(onDone);
  done.current = onDone;

  React.useEffect(() => {
    const hear = (event: MessageEvent): void => {
      const news = newsFrom(frame.current, event);
      if (news?.answer === "failed") toast.error(t("calls.failed"), news.detail, { help: "calls" });
      if (news?.answer === "over") setOver(true);
      if (news?.answer === "done") done.current();
    };
    window.addEventListener("message", hear);
    return () => window.removeEventListener("message", hear);
  }, [t]);

  React.useEffect(() => {
    if (!over) return;
    const timer = setTimeout(() => done.current(), Linger.Ms);
    return () => clearTimeout(timer);
  }, [over]);

  return (
    <iframe
      ref={frame}
      src={answerHref(answer)}
      title={t("calls.answerFrame")}
      allow="camera; microphone; display-capture; autoplay; clipboard-write"
      data-answer-frame={answer.call}
      onLoad={() => frame.current?.focus()}
      className={cn("fixed inset-0 z-[60] size-full border-0 bg-ground", over && "hidden")}
    />
  );
}
