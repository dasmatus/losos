import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import {
  deleteAnchorSession,
  getAnchorAgents,
  getAnchorSession,
  getAnchorSessions,
  getAnchorTurn,
  openAnchorSession,
  postAnchorMessage,
  putAnchorAgent,
  stopAnchorTurn,
  type AnchorAgent,
  type AnchorMessage,
  type AnchorSession,
} from "@/lib/api";
import { Bot, Plus, Send, X } from "@keyline-icons/react";

/* The anchor bots panel, LosOS Chat's teammate agents at #/anchor and
 * #/anchor/<session id>. The roster, the sessions and the turns all live
 * on the box (backend/plugins/anchor), not in the Matrix homeserver, so
 * this view reads them through lib/api and polls a turn while it runs —
 * no sync, no encryption: the box's own model answers on loopback. */

/** The anchor hash's state, shared with the chat screen's header. */
export function useHashAnchor(): [string | null, (id: string | null) => void] {
  const [id, setId] = React.useState<string | null>(() => {
    const match = /^#\/anchor\/?(.*)$/.exec(window.location.hash);
    return match === null ? null : match[1] || "";
  });
  React.useEffect(() => {
    const onHash = (): void => {
      const match = /^#\/anchor\/?(.*)$/.exec(window.location.hash);
      setId(match === null ? null : match[1] || "");
    };
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);
  const go = React.useCallback((next: string | null) => {
    window.location.hash = next === null ? "" : next === "" ? "#/anchor" : `#/anchor/${next}`;
    setId(next);
  }, []);
  return [id, go];
}

/** Poll a turn while it is queued or running, then hand the answer's
 *  session back once. */
function useTurnPoll(turnId: string | null, session: string | null, onDone: () => void): string | null {
  const t = useT();
  const [error, setError] = React.useState<string | null>(null);
  const lastTurn = React.useRef<string | null>(null);
  React.useEffect(() => {
    // A new turn clears the old error. A finished or lost one must keep
    // it: clearing whenever `turnId` becomes null would erase the reason
    // the moment the turn is released, leaving an unanswered message and
    // no explanation.
    if (turnId !== null && turnId !== lastTurn.current) {
      setError(null);
      lastTurn.current = turnId;
    }
    if (turnId === null || session === null) return;
    let live = true;
    const tick = (): void => {
      getAnchorTurn(session, turnId)
        .then((turn) => {
          if (!live) return;
          if (turn.state === "done" || turn.state === "failed" || turn.state === "stopped") {
            if (turn.state === "failed") setError(turn.error ?? t("chat.anchor.turnFailed"));
            onDone();
          }
        })
        .catch(() => {
          if (!live) return;
          // A turn that is gone (expired, evicted) will never answer:
          // release the composer instead of polling a 404 forever.
          setError(t("chat.anchor.turnLost"));
          onDone();
        });
    };
    const handle = setInterval(tick, 1200);
    tick();
    return () => {
      live = false;
      clearInterval(handle);
    };
  }, [turnId, session, onDone, t]);
  return error;
}

function AgentForm({ onDone }: { onDone: (agent: AnchorAgent) => void }) {
  const t = useT();
  const [display, setDisplay] = React.useState("");
  const [title, setTitle] = React.useState("");
  const [description, setDescription] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const ready = display.trim() !== "" && title.trim() !== "" && description.trim() !== "";
  const submit = (): void => {
    const slug = display.trim().toLowerCase().replaceAll(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 32);
    if (slug === "" || !ready) return;
    setBusy(true);
    setError(null);
    putAnchorAgent({ slug, display: display.trim(), title: title.trim(), description: description.trim() })
      .then(() => onDone({ slug, display: display.trim(), title: title.trim(), description: description.trim() }))
      .catch((e) => {
        setBusy(false);
        setError(e instanceof Error && e.message !== "" ? e.message : t("chat.anchor.agentFailed"));
      });
  };
  return (
    <div className="flex flex-col gap-2 p-4">
      <p className="text-[13.5px] text-muted">{t("chat.anchor.newAgent")}</p>
      <Input value={display} onChange={(e) => setDisplay(e.target.value)} placeholder={t("chat.anchor.agentName")} />
      <Input value={title} onChange={(e) => setTitle(e.target.value)} placeholder={t("chat.anchor.agentTitle")} />
      <Input value={description} onChange={(e) => setDescription(e.target.value)} placeholder={t("chat.anchor.agentWhat")} />
      {error !== null && <p className="text-[12.5px] text-warn">{error}</p>}
      <Button size="sm" disabled={busy || !ready} onClick={submit}>
        {busy ? <Spinner size={14} /> : t("chat.anchor.agentMake")}
      </Button>
    </div>
  );
}

function SessionForm({
  agents,
  onDone,
  onAgent,
}: {
  agents: AnchorAgent[];
  onDone: (session: AnchorSession) => void;
  onAgent: (agent: AnchorAgent) => void;
}) {
  const t = useT();
  const [name, setName] = React.useState("");
  const [members, setMembers] = React.useState<string[]>([]);
  const [making, setMaking] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  // The server takes one to eight members; the form must not offer more.
  const MAX_MEMBERS = 8;
  const toggle = (slug: string): void => {
    setError(null);
    setMembers((list) =>
      list.includes(slug) ? list.filter((s) => s !== slug) : list.length < MAX_MEMBERS ? [...list, slug] : list,
    );
  };
  const submit = (): void => {
    if (members.length === 0) return;
    setBusy(true);
    setError(null);
    openAnchorSession({ name: name.trim() || members.join(", "), members })
      .then((session) => onDone(session))
      .catch((e) => {
        setBusy(false);
        setError(e instanceof Error && e.message !== "" ? e.message : t("chat.anchor.sessionFailed"));
      });
  };
  if (making) return <AgentForm onDone={(agent) => { setMaking(false); onAgent(agent); }} />;
  return (
    <div className="flex flex-col gap-2 p-4">
      <Input value={name} onChange={(e) => setName(e.target.value)} placeholder={t("chat.anchor.sessionName")} />
      <div className="flex flex-wrap gap-1.5">
        {agents.length === 0 && <p className="text-[13.5px] text-muted">{t("chat.anchor.noAgents")}</p>}
        {agents.map((agent) => (
          <button
            key={agent.slug}
            type="button"
            onClick={() => toggle(agent.slug)}
            className={cn(
              "rounded-full border border-line px-2.5 py-1 text-[12.5px]",
              members.includes(agent.slug) ? "bg-ink text-surface" : "hover:bg-sunk",
            )}
          >
            {agent.display}
          </button>
        ))}
      </div>
      {error !== null && <p className="text-[12.5px] text-warn">{error}</p>}
      <div className="flex gap-2">
        <Button size="sm" variant="secondary" onClick={() => setMaking(true)}>
          <KeylineIcon icon={Plus} size={14} strokeWidth={1.5} aria-hidden="true" />
          {t("chat.anchor.newAgent")}
        </Button>
        <Button size="sm" disabled={busy || members.length === 0} onClick={submit}>
          {busy ? <Spinner size={14} /> : t("chat.anchor.open")}
        </Button>
      </div>
    </div>
  );
}

function Message({ message }: { message: AnchorMessage }) {
  const mine = message.kind === "person";
  return (
    <li className={cn("flex flex-col", mine ? "items-end" : "items-start")}>
      {message.author !== "" && <p className="text-[12px] text-muted">{message.author}</p>}
      <div
        className={cn(
          "max-w-[46rem] whitespace-pre-wrap rounded-2xl px-3.5 py-2 text-[13.5px]",
          mine ? "bg-ink text-surface" : "bg-sunk",
        )}
      >
        {message.text}
      </div>
    </li>
  );
}

/** One anchor session: its messages, the composer, and the turn running. */
export function AnchorRoom({ id, onBack }: { id: string; onBack: () => void }) {
  const t = useT();
  const [state, setState] = React.useState<{ session: AnchorSession; messages: AnchorMessage[] } | null>(null);
  const [text, setText] = React.useState("");
  const [turnId, setTurnId] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const [agent, setAgent] = React.useState<string | null>(null);
  const [sendError, setSendError] = React.useState<string | null>(null);
  const members = state?.session.members ?? [];
  // The agent that answers: the picked one while it is a member, else the first.
  const answering = agent !== null && members.includes(agent) ? agent : (members[0] ?? null);
  const refresh = React.useCallback(() => {
    getAnchorSession(id)
      .then(setState)
      .catch(() => setState(null))
      .finally(() => {
        setBusy(false);
        setTurnId(null);
      });
  }, [id]);
  const turnError = useTurnPoll(turnId, id, refresh);
  React.useEffect(() => {
    let live = true;
    getAnchorSession(id)
      .then((s) => live && setState(s))
      .catch(() => live && setState(null));
    // Keep the room fresh: a turn started before this room opened, or a
    // message another agent sent, lands here without a reload.
    const tick = (): void => {
      getAnchorSession(id)
        .then((s) => live && setState(s))
        .catch(() => {});
    };
    const handle = setInterval(tick, 2500);
    return () => {
      live = false;
      clearInterval(handle);
    };
  }, [id, refresh]);
  const send = (): void => {
    const body = text.trim();
    if (body === "") return;
    setBusy(true);
    setSendError(null);
    postAnchorMessage(id, { text: body, agent: answering ?? undefined })
      .then((turn) => {
        setText("");
        setState((s) =>
          s
            ? {
                ...s,
                messages: [
                  ...s.messages,
                  { id: `local-${turn.id}`, kind: "person", author: "", text: body, at: 0 },
                ],
              }
            : s,
        );
        setTurnId(turn.id);
      })
      .catch((e) => {
        setBusy(false);
        setSendError(e instanceof Error && e.message !== "" ? e.message : t("chat.anchor.turnFailed"));
      });
  };
  const stop = (): void => {
    if (turnId !== null) void stopAnchorTurn(id, turnId);
  };
  return (
    <section className="flex min-w-0 flex-1 flex-col">
      <div className="flex items-center gap-2 border-b border-hair px-4 py-2.5">
        <Button variant="ghost" size="icon" aria-label={t("chat.back")} onClick={onBack}>
          <KeylineIcon icon={Bot} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
        <h2 className="min-w-0 flex-1 truncate text-[15px] font-semibold tracking-tight">
          {state?.session.name ?? id}
        </h2>
        <p className="shrink-0 text-[12px] text-muted">{state?.session.members.join(", ")}</p>
      </div>
      <ol className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-4">
        {state?.messages.map((message) => <Message key={message.id} message={message} />)}
        {turnId !== null && (
          <li className="flex items-center gap-2 text-[13px] text-muted">
            <Spinner size={14} />
            {t("chat.anchor.thinking")}
            <Button variant="ghost" size="sm" onClick={stop}>
              {t("chat.anchor.stop")}
            </Button>
          </li>
        )}
      </ol>
      {(turnError !== null || sendError !== null || state === null) && (
        <p className="px-4 pb-1 text-[12.5px] text-warn">{turnError ?? sendError ?? t("chat.anchor.closed")}</p>
      )}
      <div className="flex items-center gap-2 border-t border-hair p-3">
        {members.length > 1 && (
          <select
            aria-label={t("chat.anchor.answering")}
            value={answering ?? ""}
            onChange={(e) => setAgent(e.target.value)}
            disabled={busy || turnId !== null}
            className="h-8 rounded-md border border-line bg-surface px-1.5 text-[12.5px]"
          >
            {members.map((slug) => (
              <option key={slug} value={slug}>
                {slug}
              </option>
            ))}
          </select>
        )}
        <Input
          value={text}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              send();
            }
          }}
          placeholder={t("chat.anchor.placeholder")}
          disabled={busy || turnId !== null}
        />
        <Button size="icon" aria-label={t("chat.anchor.send")} onClick={send} disabled={busy || turnId !== null || text.trim() === ""}>
          <KeylineIcon icon={Send} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      </div>
    </section>
  );
}

/** The whole anchor panel: the sessions on the left, the open one right. */
export function AnchorView({ onBack }: { onBack: () => void }) {
  const t = useT();
  const [open, setOpen] = useHashAnchor();
  const [agents, setAgents] = React.useState<AnchorAgent[]>([]);
  const [sessions, setSessions] = React.useState<AnchorSession[]>([]);
  const [making, setMaking] = React.useState(false);
  const refresh = React.useCallback(() => {
    getAnchorAgents()
      .then((r) => setAgents(r.agents))
      .catch(() => setAgents([]));
    getAnchorSessions()
      .then((r) => setSessions(r.sessions))
      .catch(() => setSessions([]));
  }, []);
  React.useEffect(refresh, [refresh]);
  const openId = open !== null && open !== "" ? open : null;
  return (
    <>
      <section
        aria-label={t("chat.anchor.list")}
        className={cn("min-w-0 flex-1 flex-col md:flex md:w-72 md:flex-none md:border-r md:border-line lg:w-80", openId !== null ? "hidden" : "flex")}
      >
        <div className="flex items-center gap-2 border-b border-hair px-4 py-2.5">
          <Button variant="ghost" size="icon" aria-label={t("chat.back")} onClick={onBack}>
            <KeylineIcon icon={Bot} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </Button>
          <h2 className="min-w-0 flex-1 truncate text-[15px] font-semibold tracking-tight">{t("chat.anchor.list")}</h2>
          <Button variant="ghost" size="icon" aria-label={t("chat.anchor.new")} onClick={() => setMaking(true)}>
            <KeylineIcon icon={Plus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </Button>
        </div>
        {making ? (
          <SessionForm
            agents={agents}
            onAgent={(agent) => setAgents((list) => [...list, agent].sort((a, b) => a.slug.localeCompare(b.slug)))}
            onDone={(session) => {
              setMaking(false);
              refresh();
              setOpen(session.id);
            }}
          />
        ) : (
          <ul>
            {sessions.length === 0 && (
              <li className="px-4 py-3 text-[13.5px] text-muted">{t("chat.anchor.empty")}</li>
            )}
            {sessions.map((session) => (
              <li key={session.id} className="flex items-stretch border-b border-hair">
                <button
                  type="button"
                  onClick={() => setOpen(session.id)}
                  className="min-w-0 flex-1 px-4 py-2.5 text-left hover:bg-sunk"
                >
                  <p className="truncate text-[13.5px] font-medium">{session.name}</p>
                  <p className="truncate text-[12px] text-muted">{session.members.join(", ")}</p>
                </button>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t("chat.anchor.delete")}
                  title={t("chat.anchor.delete")}
                  onClick={() => {
                    deleteAnchorSession(session.id)
                      .then(() => {
                        setSessions((list) => list.filter((s) => s.id !== session.id));
                        if (openId === session.id) setOpen("");
                      })
                      .catch(() => {});
                  }}
                >
                  <KeylineIcon icon={X} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                </Button>
              </li>
            ))}
          </ul>
        )}
      </section>
      {openId !== null ? (
        <AnchorRoom key={openId} id={openId} onBack={() => setOpen("")} />
      ) : (
        <section className="hidden min-w-0 flex-1 items-center justify-center p-6 md:flex">
          <p className="max-w-sm text-center text-[13.5px] text-muted">{t("chat.anchor.pick")}</p>
        </section>
      )}
    </>
  );
}
