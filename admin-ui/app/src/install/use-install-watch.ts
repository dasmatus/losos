/* The live install watcher: the first status read, the event stream, and
 * reconnection that keeps trying while the box reboots. */

import * as React from "react";
import { ConnectionState, InstallStatus, type LogEntry, type Measure, type WatchSnapshot } from "./types";

enum Timing {
  TickMs = 1000,
  ReconnectMs = 2000,
  MaxLogs = 500,
}

export interface InstallWatch {
  snapshot: WatchSnapshot | null;
  logs: LogEntry[];
  connection: ConnectionState;
  elapsedSecs: number;
  retry: () => void;
}

function mergeLogs(current: LogEntry[], incoming: LogEntry[]): LogEntry[] {
  if (incoming.length === 0) return current;
  const bySeq = new Map<number, LogEntry>();
  for (const entry of current) bySeq.set(entry.seq, entry);
  for (const entry of incoming) bySeq.set(entry.seq, entry);
  return [...bySeq.values()].sort((a, b) => a.seq - b.seq).slice(-Timing.MaxLogs);
}

function parseEvent<T>(event: Event): T | null {
  if (!(event instanceof MessageEvent) || typeof event.data !== "string") return null;
  try {
    return JSON.parse(event.data) as T;
  } catch {
    return null;
  }
}

function isFinished(watch: WatchSnapshot): boolean {
  return watch.status === InstallStatus.Succeeded || watch.rebooting;
}

export function useInstallWatch(): InstallWatch {
  const [snapshot, setSnapshot] = React.useState<WatchSnapshot | null>(null);
  const [logs, setLogs] = React.useState<LogEntry[]>([]);
  const [connection, setConnection] = React.useState<ConnectionState>(ConnectionState.Connecting);
  const [elapsedSecs, setElapsedSecs] = React.useState(0);
  const [attempt, setAttempt] = React.useState(0);
  const latest = React.useRef<WatchSnapshot | null>(null);
  const origin = React.useRef({ secs: 0, at: Date.now() });

  const applySnapshot = React.useCallback((next: WatchSnapshot, connected: boolean) => {
    latest.current = next;
    origin.current = { secs: next.elapsedSecs, at: Date.now() };
    setSnapshot(next);
    setElapsedSecs(next.elapsedSecs);
    setLogs((prev) => mergeLogs(prev, next.logs));
    if (connected) {
      setConnection(isFinished(next) ? ConnectionState.Rebooting : ConnectionState.Live);
    }
  }, []);

  React.useEffect(() => {
    let stopped = false;
    let source: EventSource | null = null;
    let timer = 0;
    const abort = new AbortController();

    const connect = () => {
      if (stopped) return;
      source = new EventSource("/api/install/events");
      const onSnapshot = (event: Event) => {
        const data = parseEvent<WatchSnapshot>(event);
        if (data !== null && !stopped) applySnapshot(data, true);
      };
      source.addEventListener("snapshot", onSnapshot);
      source.addEventListener("status", onSnapshot);
      source.addEventListener("measure", (event) => {
        const measure = parseEvent<Measure>(event);
        if (measure !== null && !stopped) setSnapshot((prev) => (prev === null ? prev : { ...prev, measure }));
      });
      source.addEventListener("log", (event) => {
        const entry = parseEvent<LogEntry>(event);
        if (entry !== null && !stopped) setLogs((prev) => mergeLogs(prev, [entry]));
      });
      source.onopen = () => {
        if (stopped) return;
        const current = latest.current;
        setConnection(
          current !== null && isFinished(current)
            ? ConnectionState.Rebooting
            : ConnectionState.Live,
        );
      };
      source.onerror = () => {
        if (stopped) return;
        source?.close();
        source = null;
        const current = latest.current;
        setConnection(
          current !== null && isFinished(current)
            ? ConnectionState.Rebooting
            : ConnectionState.Reconnecting,
        );
        timer = window.setTimeout(connect, Timing.ReconnectMs);
      };
    };

    const load = async () => {
      try {
        const response = await fetch("/api/install/status", {
          signal: abort.signal,
          cache: "no-store",
        });
        if (!response.ok) throw new Error(`status ${response.status}`);
        const data = (await response.json()) as WatchSnapshot;
        // The stream may have answered first, and what it says is newer.
        if (stopped) return;
        if (latest.current === null) applySnapshot(data, false);
        else setLogs((prev) => mergeLogs(prev, data.logs));
      } catch {
        if (!stopped && latest.current === null) setConnection(ConnectionState.Reconnecting);
      }
    };

    connect();
    void load();

    return () => {
      stopped = true;
      abort.abort();
      window.clearTimeout(timer);
      source?.close();
    };
  }, [applySnapshot, attempt]);

  const running = snapshot?.status === InstallStatus.Running;
  React.useEffect(() => {
    if (!running) return;
    const id = window.setInterval(() => {
      setElapsedSecs(origin.current.secs + Math.floor((Date.now() - origin.current.at) / 1000));
    }, Timing.TickMs);
    return () => window.clearInterval(id);
  }, [running]);

  const retry = React.useCallback(() => {
    setConnection(ConnectionState.Connecting);
    setAttempt((n) => n + 1);
  }, []);

  return { snapshot, logs, connection, elapsedSecs, retry };
}
