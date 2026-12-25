import { StatusDot, type DotState } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { T3CodeState, type T3CodeMachine } from "@/lib/t3code";
import { cn } from "@/lib/utils";
import { Row, RowText, StackRow } from "./rows";
import { ArrowUpRight, Copy } from "@keyline-icons/react";

/* One T3 Code machine: where it stands and, while it waits, the code that
 * signs it in. The code is private, so presentation mode hides it. */

class Look {
  private static readonly dot: Record<T3CodeState, DotState> = {
    [T3CodeState.Starting]: "pending",
    [T3CodeState.Waiting]: "warn",
    [T3CodeState.Ready]: "ok",
    [T3CodeState.Failed]: "crit",
    [T3CodeState.Unavailable]: "idle",
  };

  private static readonly word: Record<T3CodeState, MessageKey> = {
    [T3CodeState.Starting]: "t3code.state.starting",
    [T3CodeState.Waiting]: "t3code.state.waiting",
    [T3CodeState.Ready]: "t3code.state.ready",
    [T3CodeState.Failed]: "t3code.state.failed",
    [T3CodeState.Unavailable]: "t3code.state.unavailable",
  };

  static dotOf(state: T3CodeState): DotState {
    return Look.dot[state];
  }

  static wordOf(state: T3CodeState): MessageKey {
    return Look.word[state];
  }
}

export function T3CodeMachineRow({ machine }: { machine: T3CodeMachine }) {
  const t = useT();
  const { number, state, code, url, problem } = machine;
  const head = (
    <>
      <RowText title={t("t3code.machine", { number })} detail={state === T3CodeState.Failed ? problem : null} />
      <span className="flex shrink-0 items-center gap-2 text-[13px] text-ink">
        <StatusDot state={Look.dotOf(state)} />
        <span role="status">{t(Look.wordOf(state))}</span>
      </span>
    </>
  );
  if (state !== T3CodeState.Waiting || code === null) {
    return <Row data-testid={`t3code-machine-${number}`}>{head}</Row>;
  }
  return (
    <StackRow data-testid={`t3code-machine-${number}`}>
      <div className="flex items-center justify-between gap-4">{head}</div>
      <SignIn code={code} url={url} />
    </StackRow>
  );
}

function SignIn({ code, url }: { code: string; url: string | null }) {
  const t = useT();
  const copy = () => {
    void navigator.clipboard
      .writeText(code)
      .then(() => toast.done(t("t3code.copied")))
      .catch(() => undefined);
  };
  return (
    <div className="flex flex-wrap items-center gap-2">
      <code
        data-private=""
        aria-label={t("t3code.code")}
        className="rounded-control border border-line bg-sunk px-3 py-1 font-mono text-[18px] leading-relaxed font-medium tracking-wider text-ink select-all"
      >
        {code}
      </code>
      <Button variant="secondary" size="sm" onClick={copy}>
        <KeylineIcon icon={Copy} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("t3code.copy")}
      </Button>
      {url !== null && (
        <a href={url} target="_blank" rel="noopener noreferrer" className={cn(buttonVariants({ size: "sm" }))}>
          {t("t3code.open")}
          <KeylineIcon icon={ArrowUpRight} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </a>
      )}
    </div>
  );
}
