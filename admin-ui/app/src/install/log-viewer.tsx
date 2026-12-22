import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { ArrowDown } from "@keyline-icons/react";
import type { LogEntry } from "./types";

function atBottom(element: HTMLDivElement | null): boolean {
  if (element === null) return true;
  return element.scrollHeight - element.scrollTop - element.clientHeight < 16;
}

export function LogViewer({ logs }: { logs: LogEntry[] }) {
  const t = useT();
  const scroller = React.useRef<HTMLDivElement>(null);
  const [paused, setPaused] = React.useState(false);

  React.useEffect(() => {
    if (paused) return;
    const element = scroller.current;
    if (element !== null) element.scrollTop = element.scrollHeight;
  }, [logs, paused]);

  const onScroll = () => {
    setPaused(!atBottom(scroller.current));
  };

  const jump = () => {
    const element = scroller.current;
    if (element !== null) element.scrollTop = element.scrollHeight;
    setPaused(false);
  };

  return (
    <section aria-label={t("installWatch.log.title")} className="flex flex-col gap-2">
      <div className="flex items-center justify-between gap-2">
        <h2 className="text-[13px] font-medium text-ink">{t("installWatch.log.title")}</h2>
        <Badge variant="neutral" className="text-ink">{t("installWatch.log.count", { count: logs.length })}</Badge>
      </div>
      {logs.length === 0 ? (
        <p className="rounded-control border border-line bg-sunk px-3 py-6 text-center text-[12.5px] text-ink">
          {t("installWatch.log.empty")}
        </p>
      ) : (
        <div className="relative">
          <div
            ref={scroller}
            role="log"
            aria-live="polite"
            aria-label={t("installWatch.log.autoScroll")}
            tabIndex={0}
            onScroll={onScroll}
            className="numeric max-h-56 overflow-y-auto rounded-control border border-line bg-sunk px-3 py-2 text-[12px] leading-relaxed break-words whitespace-pre-wrap text-ink focus-visible:outline-none"
          >
            {logs.map((entry) => (
              <div key={entry.seq} data-log-seq={entry.seq}>
                {entry.line}
              </div>
            ))}
          </div>
          {paused && (
            <div className="absolute inset-x-0 bottom-2 flex justify-center">
              <Button size="xs" variant="secondary" onClick={jump}>
                <KeylineIcon
                  icon={ArrowDown}
                  size={13}
                  strokeWidth={1.5}
                  color="currentColor"
                  aria-hidden="true"
                />
                <span>{t("installWatch.log.jump")}</span>
              </Button>
            </div>
          )}
        </div>
      )}
    </section>
  );
}
