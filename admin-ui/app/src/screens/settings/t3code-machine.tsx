import { StatusDot, type DotState } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { T3CodeState, type T3CodeEdge, type T3CodeMachine, type T3CodeStanding } from "@/lib/t3code";
import { cn } from "@/lib/utils";
import { Row, RowText, StackRow, type RowTextProps } from "./rows";
import { ArrowUpRight, Copy } from "@keyline-icons/react";

/* The T3 Code machine of this box, and the row it shares with the T3 Code on
 * the edge: where that stands and, while it waits, the code that signs it in.
 * The code is private, so presentation mode hides it. */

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

export function T3CodeMachineRow({ machine, edge }: { machine: T3CodeMachine; edge: T3CodeEdge | null }) {
  const t = useT();
  const { state, problem } = machine;
  const ready = state === T3CodeState.Ready;
  const signedIn = edge?.away === null && edge.state === T3CodeState.Ready;
  const agents = ready && signedIn ? t("t3code.machine.agents", { count: edge.sessions }) : null;
  return (
    <T3CodeRow
      data-testid="t3code-machine"
      title={t("t3code.machine")}
      hint={t("t3code.machine.hint")}
      detail={state === T3CodeState.Failed ? problem : agents}
      standing={{ state, code: null, url: null }}
      word={ready ? "t3code.machine.ready" : undefined}
    />
  );
}

interface RowProps extends Pick<RowTextProps, "title" | "hint" | "detail"> {
  standing: T3CodeStanding;
  /** What the state is called when the usual word does not fit. */
  word?: MessageKey;
  "data-testid": string;
}

/** Something that runs T3 Code: its name, its state and the code it waits with. */
export function T3CodeRow({ title, hint, detail, standing, word, "data-testid": testId }: RowProps) {
  const t = useT();
  const { state, code, url } = standing;
  const head = (
    <>
      <RowText title={title} hint={hint} detail={detail} />
      <span className="flex shrink-0 items-center gap-2 text-[13px] text-ink">
        <StatusDot state={Look.dotOf(state)} />
        <span role="status">{t(word ?? Look.wordOf(state))}</span>
      </span>
    </>
  );
  if (state !== T3CodeState.Waiting || code === null) {
    return <Row data-testid={testId}>{head}</Row>;
  }
  return (
    <StackRow data-testid={testId}>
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
