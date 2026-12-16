/* Ask the box's own AI about something the person is looking at: a mail
 * thread, a file in LosOS Cloud, a note.
 *
 *   <AskAiButton label="Summarise" sources={() => [{ title, text }]}
 *     question="Summarise this in a few sentences." context="mail" />
 *
 * The page reads the material with the person's own session and sends it to
 * /api/assistant (backend/plugins/assistant), so the model sees only what
 * the person chose to show it, and nothing leaves the box. With `question`
 * the ask goes at once; without one the person types it. The button is drawn
 * only while the box's model is pulled and answering: a box without one has
 * nothing to ask, and a button there could only fail. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { askOnDevice } from "@/ai/on-device/ask";
import { onDeviceAi } from "@/ai/on-device/engine";
import { fallbackAfterDeviceError } from "@/ai/on-device/route";
import { checkAiRoute, featureForAskContext, useAiRoute } from "@/ai/on-device/use-ai-route";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Progress } from "@/components/ui/progress";
import { Spinner } from "@/components/ui/spinner";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { ApiError, askAssistant, getAssistantAsk, stopAssistantAsk, type AssistantAsk, type AssistantSource } from "@/lib/api";
import { saveToCloud } from "@/lib/cloud-files";
import { useLocale, useT } from "@/lib/i18n-react";
import { recordNotification } from "@/lib/notification-center";
import { Copy, StickyNotePlus, WandSparkles } from "@keyline-icons/react";
import { Hint } from "@/components/hint";

/** Where an ask was made from, for the help link and the tests. */
export type AskContext = "mail" | "cloud" | "notes" | "chat" | "git" | "office" | "diagrams";

/** Whether anything answers this context, asked once per page. The route
 *  applies the master switch and this context's own switch (Office, or Ask
 *  AI in the other apps) and, for the box route, its assistant status, so
 *  Off means no button on this device or on the box. */
export function assistantReady(context: AskContext): Promise<boolean> {
  return checkAiRoute(featureForAskContext(context)).then(
    (info) => info.route !== "off",
    () => false,
  );
}

export function useAssistant(context: AskContext): boolean {
  return useAiRoute(featureForAskContext(context)).route !== "off";
}

export interface AskAiProps {
  /** What the model reads, gathered when the person asks. */
  sources: () => AssistantSource[] | Promise<AssistantSource[]>;
  /** Ask this at once; without it the person types the question. */
  question?: string;
  context: AskContext;
}

export function AskAiButton({ compact = false, label, ...ask }: AskAiProps & { compact?: boolean; label: string }) {
  const ready = useAssistant(ask.context);
  const [open, setOpen] = React.useState(false);
  if (!ready) return null;
  const icon = <KeylineIcon icon={WandSparkles} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />;
  return (
    <>
      {compact ? (
        <Tooltip>
          <TooltipTrigger
            render={
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={label}
                data-action="ask-ai"
                onClick={() => setOpen(true)}
              />
            }
          >
            {icon}
          </TooltipTrigger>
          <TooltipContent side="bottom">{label}</TooltipContent>
        </Tooltip>
      ) : (
        <Button variant="ghost" size="sm" data-action="ask-ai" onClick={() => setOpen(true)}>
          {icon}
          {label}
        </Button>
      )}
      <AskAiDialog open={open} onOpenChange={setOpen} {...ask} />
    </>
  );
}

type Run =
  | { state: "asking" }
  | { state: "reading" }
  | { state: "waiting" }
  | { state: "answering"; ask: AssistantAsk }
  | { state: "answering-device"; answer: string; downloading: { loaded: number; total: number } | null; done: boolean }
  | { state: "error"; message: string };

const POLL_MS = 1000;
const BUSY_RETRY_MS = 4000;

function isStopped(error: unknown): boolean {
  return typeof error === "object" && error !== null && (error as { name?: unknown }).name === "AbortError";
}

const sleep = (ms: number, signal: AbortSignal) =>
  new Promise<void>((resolve, reject) => {
    const timer = window.setTimeout(resolve, ms);
    signal.addEventListener("abort", () => {
      window.clearTimeout(timer);
      reject(new DOMException("stopped", "AbortError"));
    });
  });

const finished = (a: AssistantAsk) => a.state === "done" || a.state === "failed" || a.state === "stopped";

/** The dialog on its own, for a caller that opens it from a menu. */
export function AskAiDialog({
  open,
  onOpenChange,
  sources,
  question: preset,
  context,
  use,
}: AskAiProps & {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  /** Put the answer back where the material came from: a selection it replaces. */
  use?: { label: string; onUse: (answer: string) => void };
}) {
  const t = useT();
  const lang = useLocale();
  const id = React.useId();
  const [question, setQuestion] = React.useState("");
  const [run, setRun] = React.useState<Run>({ state: "asking" });
  const [title, setTitle] = React.useState("");
  const ctl = React.useRef<AbortController | null>(null);

  const feature = featureForAskContext(context);

  const go = React.useCallback(
    async (q: string) => {
      ctl.current?.abort();
      const abort = new AbortController();
      ctl.current = abort;
      const { signal } = abort;
      try {
        setRun({ state: "reading" });
        const material = await sources();
        if (signal.aborted) return;
        setTitle(material[0]?.title ?? "");

        const info = await checkAiRoute(feature);
        if (signal.aborted) return;
        if (info.route === "off") {
          setRun({ state: "error", message: t("together.ai.failed") });
          return;
        }

        if (info.route === "device") {
          try {
            let streamed = "";
            const engine = onDeviceAi();
            setRun({ state: "answering-device", answer: "", downloading: null, done: false });
            if (engine.status !== "ready") {
              if (signal.aborted) return;
              setRun({ state: "answering-device", answer: "", downloading: { loaded: 0, total: 0 }, done: false });
              await engine.load((loaded, total) => {
                if (signal.aborted) return;
                setRun((prev) => (prev.state === "answering-device" ? { ...prev, downloading: { loaded, total } } : prev));
              });
              if (signal.aborted) throw new DOMException("stopped", "AbortError");
            }
            setRun((prev) => (prev.state === "answering-device" ? { ...prev, downloading: null } : prev));
            const answer = await askOnDevice(
              { question: q, sources: material, lang },
              {
                signal,
                onText: (delta) => {
                  if (signal.aborted) return;
                  streamed += delta;
                  const next = streamed;
                  setRun((prev) => (prev.state === "answering-device" ? { ...prev, answer: next, downloading: null } : prev));
                },
              },
            );
            if (signal.aborted) throw new DOMException("stopped", "AbortError");
            setRun({ state: "answering-device", answer: answer === "" ? streamed : answer, downloading: null, done: true });
            recordNotification({
              title: t("notifications.assistant.answer"),
              description: material[0]?.title ?? q,
              source: "assistant",
              tone: "success",
            });
            return;
          } catch (error) {
            if (signal.aborted || isStopped(error)) return;
            onDeviceAi().markFailed(error instanceof Error ? error.message : String(error));
            if (fallbackAfterDeviceError(feature, info) !== "box") {
              setRun({ state: "error", message: error instanceof Error ? error.message : "" });
              return;
            }
          }
        }

        let ask: AssistantAsk | null = null;
        while (ask === null) {
          try {
            ask = await askAssistant({ question: q, sources: material, lang, context }, { signal });
          } catch (error) {
            if (!(error instanceof ApiError && error.status === 429)) throw error;
            setRun({ state: "waiting" });
            await sleep(BUSY_RETRY_MS, signal);
          }
        }
        setRun({ state: "answering", ask });
        while (!finished(ask)) {
          await sleep(POLL_MS, signal);
          ask = await getAssistantAsk(ask.id, { signal });
          setRun({ state: "answering", ask });
        }
        // The answer is worth keeping after this dialog closes. A record,
        // never a toast: the model's words are already on screen here.
        if (ask.state === "done") {
          recordNotification({
            title: t("notifications.assistant.answer"),
            description: material[0]?.title ?? q,
            source: "assistant",
            tone: "success",
          });
        }
      } catch (error) {
        if (signal.aborted || isStopped(error)) return;
        setRun({ state: "error", message: error instanceof Error ? error.message : "" });
      }
    },
    [sources, lang, t, context, feature],
  );

  // Opening with a preset question asks it at once; closing stops waiting.
  React.useEffect(() => {
    if (!open) {
      ctl.current?.abort();
      return;
    }
    setQuestion("");
    if (preset !== undefined) void go(preset);
    else {
      setRun({ state: "asking" });
      void Promise.resolve(sources()).then(
        (m) => setTitle(m[0]?.title ?? ""),
        () => setTitle(""),
      );
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps -- once per opening
  }, [open]);

  const stop = () => {
    if (run.state === "answering" && !finished(run.ask)) void stopAssistantAsk(run.ask.id).catch(() => undefined);
    ctl.current?.abort();
    if (run.state === "answering") setRun({ state: "answering", ask: { ...run.ask, state: "stopped" } });
    else if (run.state === "answering-device") setRun({ ...run, downloading: null, done: true });
    else if (run.state === "reading" || run.state === "waiting") setRun({ state: "asking" });
    else setRun({ state: "asking" });
  };

  const answer =
    run.state === "answering" ? run.ask.answer : run.state === "answering-device" ? run.answer : "";
  const working =
    run.state === "reading" ||
    run.state === "waiting" ||
    (run.state === "answering" && !finished(run.ask)) ||
    (run.state === "answering-device" && !run.done);
  const answeredOn = answer === "" ? null : run.state === "answering-device" ? "device" : run.state === "answering" ? "box" : null;

  const copy = () =>
    void navigator.clipboard.writeText(answer).then(
      () => toast.done(t("together.ai.copy")),
      () => undefined,
    );

  const saveNote = async () => {
    const name = `${(title || t("together.ai.title")).replace(/[\\/:*?"<>|]+/g, " ").trim().slice(0, 80)}.md`;
    const body = `# ${title || t("together.ai.title")}\n\n${answer}\n`;
    try {
      await saveToCloud(new Blob([body], { type: "text/markdown" }), { folder: "Notes", name });
      toast.done(t("together.save.done"), t("together.save.where", { folder: "Notes" }));
    } catch (error) {
      toast.error(t("together.save.failed"), error instanceof Error ? error.message : undefined, { help: context === "mail" ? "mail" : "apps" });
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      labelledBy={`${id}-title`}
      describedBy={`${id}-private`}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
      data-slot="ask-ai"
      data-context={context}
    >
      <DialogHeader>
        <Hint text={t("together.ai.private")} id={`${id}-private`} focusable={false} forward>
          <DialogTitle id={`${id}-title`} className="flex w-fit items-center gap-2">
            <KeylineIcon icon={WandSparkles} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("together.ai.title")}
          </DialogTitle>
        </Hint>
        {title !== "" && <DialogDescription className="truncate">{t("together.ai.about", { title })}</DialogDescription>}
      </DialogHeader>
      <DialogBody className="flex flex-col gap-3">
        {run.state === "asking" ? (
          <form
            id={`${id}-form`}
            className="flex flex-col gap-1.5"
            onSubmit={(event) => {
              event.preventDefault();
              if (question.trim() !== "") void go(question.trim());
            }}
          >
            <label htmlFor={`${id}-q`} className="text-[13px] font-medium">
              {t("together.ai.question")}
            </label>
            <Textarea
              id={`${id}-q`}
              rows={3}
              autoFocus
              maxLength={2000}
              value={question}
              placeholder={t("together.ai.placeholder")}
              onChange={(event) => setQuestion(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter" && (event.metaKey || event.ctrlKey)) event.currentTarget.form?.requestSubmit();
              }}
            />
          </form>
        ) : run.state === "error" ? (
          <p className="text-[13px] text-crit" role="alert">
            {t("together.ai.failed")}
            {run.message !== "" && `: ${run.message}`}
          </p>
        ) : (
          <div className="flex flex-col gap-2" aria-live="polite" aria-busy={working}>
            {answer !== "" && (
              <p data-slot="ai-answer" className="rounded-control bg-sunk px-3 py-2.5 text-[14px] leading-relaxed whitespace-pre-wrap">
                {answer}
              </p>
            )}
            {run.state === "answering-device" && run.downloading !== null && (
              <div className="flex flex-col gap-1.5" data-slot="ai-model-download">
                <p className="text-[13px] text-muted">{t("together.ai.modelDownload")}</p>
                <Progress
                  value={run.downloading.total > 0 ? (run.downloading.loaded / run.downloading.total) * 100 : null}
                  label={t("together.ai.modelDownload")}
                />
              </div>
            )}
            {working && (
              <p className="flex items-center gap-2 text-[13px] text-muted">
                <Spinner className="size-3.5" label={t("together.ai.thinking")} />
                {run.state === "waiting" ? t("together.ai.waiting") : t("together.ai.thinking")}
              </p>
            )}
            {run.state === "answering" && run.ask.state === "failed" && (
              <p className="text-[13px] text-crit" role="alert">
                {t("together.ai.failed")}
                {run.ask.error !== undefined && `: ${run.ask.error}`}
              </p>
            )}
            {run.state === "answering" && run.ask.cut && <p className="text-[12px] text-faint">{t("together.ai.cut")}</p>}
          </div>
        )}
      </DialogBody>
      <DialogFooter>
        {run.state === "asking" ? (
          <>
            <Button variant="ghost" size="sm" className="mr-auto" onClick={() => void go(t("together.ai.summary"))} data-action="summarise">
              {t("together.ai.summarise")}
            </Button>
            <Button variant="ghost" onClick={() => onOpenChange(false)}>
              {t("together.cancel")}
            </Button>
            <Button type="submit" form={`${id}-form`} disabled={question.trim() === ""} data-action="ask">
              {t("together.ai.send")}
            </Button>
          </>
        ) : working ? (
          <Button variant="secondary" onClick={stop} data-action="stop">
            {t("together.ai.stop")}
          </Button>
        ) : (
          <>
            {answeredOn !== null && (
              <span className="mr-auto text-[12px] text-faint" data-slot="ai-answered-on">
                {answeredOn === "device" ? t("together.ai.answeredOnDevice") : t("together.ai.answeredOnBox")}
              </span>
            )}
            {answer !== "" && (
              <>
                <Button variant="ghost" size="sm" onClick={copy}>
                  <KeylineIcon icon={Copy} className="size-4" aria-hidden="true" />
                  {t("together.ai.copy")}
                </Button>
                <Button variant="ghost" size="sm" onClick={() => void saveNote()} data-action="save-note">
                  <KeylineIcon icon={StickyNotePlus} className="size-4" aria-hidden="true" />
                  {t("together.ai.saveNote")}
                </Button>
              </>
            )}
            <Button variant="secondary" onClick={() => setRun({ state: "asking" })}>
              {t("together.ai.again")}
            </Button>
            {use !== undefined && answer !== "" ? (
              <>
                <Button variant="ghost" onClick={() => onOpenChange(false)}>
                  {t("together.close")}
                </Button>
                <Button onClick={() => use.onUse(answer)} data-action="use-answer">
                  {use.label}
                </Button>
              </>
            ) : (
              <Button onClick={() => onOpenChange(false)}>{t("together.close")}</Button>
            )}
          </>
        )}
      </DialogFooter>
    </Dialog>
  );
}
