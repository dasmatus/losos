import { getLogs, type LogFilter, type LogLine, type LogSpan } from "@/lib/api";
import { pageRead, type BoxRead, type Failed } from "./box-read";

/* The newest lines of the journal for one filter, which the address holds.
 * The page (pane-logs.tsx) adds older and newer ones to them. */

export enum Lines {
  FollowMs = 3000,
  /** What is kept on screen while following; the oldest go first. */
  Most = 2000,
}

export function spans(): readonly LogSpan[] {
  return ["boot", "previous", "hour", "day", "week"];
}

function defaultFilter(): LogFilter {
  return { unit: "lososd", priority: 6, span: "boot", text: "" };
}

export function filterFrom(search: string): LogFilter {
  const q = new URLSearchParams(search);
  const usual = defaultFilter();
  const priority = Number(q.get("priority"));
  const span = q.get("span") as LogSpan;
  return {
    unit: q.get("unit") || usual.unit,
    priority: q.has("priority") && Number.isInteger(priority) && priority >= 0 && priority <= 7 ? priority : usual.priority,
    span: spans().includes(span) ? span : usual.span,
    text: q.get("q") ?? "",
  };
}

export function searchOf(filter: LogFilter): string {
  const q = new URLSearchParams({ unit: filter.unit, priority: String(filter.priority), span: filter.span });
  if (filter.text.trim() !== "") q.set("q", filter.text.trim());
  return `?${q.toString()}`;
}

export type LogsView =
  | Failed
  | {
      kind: "ready";
      /** Another for every fresh answer, which opens the list at its end. */
      answer: object;
      sources: string[];
      lines: LogLine[];
      older: string | null;
      newer: string | null;
      error: string | null;
    };

export function logsRead(filter: LogFilter): BoxRead<LogsView> {
  return pageRead<LogsView>(`logs ${searchOf(filter)}`, {
    ask: async () => {
      const reply = await getLogs(filter, {});
      return {
        kind: "ready",
        answer: {},
        sources: Array.isArray(reply.sources) ? reply.sources : [],
        lines: Array.isArray(reply.lines) ? reply.lines : [],
        older: reply.older ?? null,
        newer: reply.newer ?? null,
        error: reply.error ?? null,
      };
    },
    refused: (error) => ({ kind: "failed", message: error instanceof Error ? error.message : String(error) }),
  });
}
