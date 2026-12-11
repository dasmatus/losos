import * as React from "react";
import encodeQR from "qr";
import { KeylineIcon } from "@/lib/icon";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Spinner } from "@/components/ui/spinner";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Textarea } from "@/components/ui/textarea";
import { copyText } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { ArrowLeft, MessageSquare, Plus, Send, ShieldLock, Users } from "@keyline-icons/react";

export const SUPER_DUPER_SECURE_API = "/api/chat/super-duper-secure";

export type SuperDuperKind = "contact" | "group";

export interface SuperDuperRef {
  kind: SuperDuperKind;
  id: number;
}

export type SuperDuperChat = {
  kind: SuperDuperKind;
  id: number;
  name: string;
  ready: boolean;
};

export type SuperDuperMessage = {
  id: number;
  at: string;
  mine: boolean;
  text: string;
  from: string;
};

export type SuperDuperInvitation = {
  kind: "invitation";
  link: string;
};

export type SuperDuperSwitched = SuperDuperRef | SuperDuperInvitation;

export type SuperDuperRoute =
  | { type: "conversation"; kind: SuperDuperKind; id: number }
  | { type: "join"; link: string }
  | null;

export class SuperDuperError extends Error {
  readonly status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

async function superDuperRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers = new Headers(init.headers);
  if (init.body !== undefined && !headers.has("Content-Type")) headers.set("Content-Type", "application/json");
  const response = await fetch(`${SUPER_DUPER_SECURE_API}${path}`, {
    cache: "no-store",
    credentials: "same-origin",
    ...init,
    headers,
  });
  if (!response.ok) {
    let message = `${response.status}`;
    try {
      const body = (await response.json()) as { error?: unknown };
      if (typeof body.error === "string") message = body.error;
    } catch {
    }
    throw new SuperDuperError(response.status, message);
  }
  return (await response.json()) as T;
}

function superDuperPost<T>(path: string, body: Record<string, unknown>): Promise<T> {
  return superDuperRequest<T>(path, { method: "POST", body: JSON.stringify(body) });
}

export const superDuperSecureApi = {
  status(): Promise<{ on?: boolean; off?: boolean; suggestions?: boolean; model?: boolean }> {
    return superDuperRequest<{ on?: boolean; off?: boolean; suggestions?: boolean; model?: boolean }>("");
  },
  chats(): Promise<SuperDuperChat[]> {
    return superDuperRequest<{ chats: SuperDuperChat[] }>("/chats").then((answer) => answer.chats ?? []);
  },
  invite(): Promise<{ link: string; id?: number }> {
    return superDuperPost<{ link: string; id?: number }>("/invite", {});
  },
  connect(link: string): Promise<{ ok: true }> {
    return superDuperPost<{ ok: true }>("/connect", { link });
  },
  group(name: string): Promise<{ id: number; link: string }> {
    return superDuperPost<{ id: number; link: string }>("/group", { name });
  },
  messages(kind: SuperDuperKind, id: number, after: number | null = null): Promise<SuperDuperMessage[]> {
    const params = new URLSearchParams({ kind, id: String(id) });
    if (after !== null) params.set("after", String(after));
    return superDuperRequest<{ messages: SuperDuperMessage[] }>(`/messages?${params.toString()}`).then((answer) => answer.messages ?? []);
  },
  send(kind: SuperDuperKind, id: number, text: string): Promise<SuperDuperMessage | null> {
    return superDuperPost<{ message?: SuperDuperMessage }>("/send", { kind, id, text }).then((answer) => answer.message ?? null);
  },
};

export async function superDuperInvite(): Promise<{ link: string; id?: number }> {
  return superDuperSecureApi.invite();
}

export async function superDuperConnect(link: string): Promise<void> {
  await superDuperSecureApi.connect(link);
}

export async function superDuperCreateGroup(name: string): Promise<{ id: number; link: string }> {
  return superDuperSecureApi.group(name);
}

export async function superDuperListChats(): Promise<SuperDuperChat[]> {
  return superDuperSecureApi.chats();
}

export async function superDuperMessages(ref: SuperDuperRef, after: number | null = null): Promise<SuperDuperMessage[]> {
  return superDuperSecureApi.messages(ref.kind, ref.id, after);
}

export async function superDuperSend(ref: SuperDuperRef, text: string): Promise<SuperDuperMessage | null> {
  return superDuperSecureApi.send(ref.kind, ref.id, text);
}

export function useSuperDuperSecure(): { suggestions: boolean } | null {
  const [state, setState] = React.useState<{ suggestions: boolean } | null>(null);
  React.useEffect(() => {
    let live = true;
    superDuperSecureApi
      .status()
      .then((answer) => {
        if (!live) return;
        if (answer.on === false || answer.off === true) setState(null);
        else setState({ suggestions: answer.suggestions === true });
      })
      .catch(() => {
        if (live) setState(null);
      });
    return () => {
      live = false;
    };
  }, []);
  return state;
}

function routeHash(): string {
  return typeof window === "undefined" ? "" : window.location.hash;
}

export function parseSuperDuperHash(hash: string): SuperDuperRoute {
  if (!hash.startsWith("#")) return null;
  const path = hash.slice(1);
  if (path === "/super-duper-secure/join" || path.startsWith("/super-duper-secure/join?")) {
    const query = path.slice("/super-duper-secure/join".length + (path.includes("?") ? 1 : 0));
    const params = new URLSearchParams(query.startsWith("?") ? query.slice(1) : query);
    const link = params.get("link") ?? "";
    return { type: "join", link };
  }
  const match = /^\/super-duper-secure\/(contact|group)\/(\d+)$/.exec(path);
  if (match === null) return null;
  const kind = match[1] as SuperDuperKind;
  const id = Number(match[2]);
  if (!Number.isSafeInteger(id) || id < 0) return null;
  return { type: "conversation", kind, id };
}

export function parseSuperDuperRoute(hash: string): SuperDuperRoute {
  return parseSuperDuperHash(hash);
}

export function useSuperDuperRoute(): SuperDuperRoute {
  const [hash, setHash] = React.useState(routeHash);
  React.useEffect(() => {
    const onHash = (): void => setHash(routeHash());
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  }, []);
  return React.useMemo(() => parseSuperDuperHash(hash), [hash]);
}

export function superDuperConversationHash(ref: SuperDuperRef): string {
  return `#/super-duper-secure/${ref.kind}/${ref.id}`;
}

export function superDuperJoinHash(link: string): string {
  return `#/super-duper-secure/join?link=${encodeURIComponent(link)}`;
}

export function superDuperJoinUrl(link: string): string {
  return `/chat/${superDuperJoinHash(link)}`;
}

export function openSuperDuperConversation(ref: SuperDuperRef): void {
  window.location.hash = superDuperConversationHash(ref);
}

export function openSuperDuperJoin(link: string): void {
  window.location.hash = superDuperJoinHash(link);
}

export const SSSM_FLAGGED_PREFIX = "losos.sssm.flagged.";
export const SSSM_SWITCHED_PREFIX = "losos.sssm.switched.";

export type SensitiveCategory =
  | "tax"
  | "finance"
  | "personal"
  | "employment"
  | "health"
  | "credentials"
  | "legal";

export const SUPER_DUPER_CATEGORIES: readonly SensitiveCategory[] = [
  "tax",
  "finance",
  "personal",
  "employment",
  "health",
  "credentials",
  "legal",
];

export interface SuperDuperStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

function localStorageOrNull(): SuperDuperStorage | null {
  try {
    if (typeof window === "undefined") return null;
    return window.localStorage;
  } catch {
    return null;
  }
}

export function flaggedKey(roomId: string): string {
  return `${SSSM_FLAGGED_PREFIX}${roomId}`;
}

export function switchedKey(roomId: string): string {
  return `${SSSM_SWITCHED_PREFIX}${roomId}`;
}

export function isSuperDuperCategory(value: unknown): value is SensitiveCategory {
  return typeof value === "string" && (SUPER_DUPER_CATEGORIES as readonly string[]).includes(value);
}

export function readFlagged(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): SensitiveCategory | null {
  try {
    const raw = storage?.getItem(flaggedKey(roomId)) ?? null;
    return isSuperDuperCategory(raw) ? raw : null;
  } catch {
    return null;
  }
}

export function readFlaggedCategory(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): SensitiveCategory | null {
  return readFlagged(roomId, storage);
}

export function readSwitched(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): SuperDuperSwitched | null {
  try {
    const raw = storage?.getItem(switchedKey(roomId)) ?? null;
    if (raw === null || raw === "") return null;
    const parsed: unknown = JSON.parse(raw);
    if (parsed === null || typeof parsed !== "object") return null;
    const value = parsed as { kind?: unknown; id?: unknown; link?: unknown };
    if (value.kind === "invitation" && typeof value.link === "string" && value.link !== "") return { kind: "invitation", link: value.link };
    if ((value.kind === "contact" || value.kind === "group") && typeof value.id === "number" && Number.isInteger(value.id) && value.id >= 0) {
      return { kind: value.kind, id: value.id };
    }
    return null;
  } catch {
    return null;
  }
}

export function readSwitchedRef(roomId: string, storage: SuperDuperStorage | null = localStorageOrNull()): SuperDuperSwitched | null {
  return readSwitched(roomId, storage);
}

export function flagRoom(roomId: string, category: SensitiveCategory, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    if (!isSuperDuperCategory(category)) return;
    if (storage === null) return;
    if (storage.getItem(switchedKey(roomId)) !== null) return;
    if (storage.getItem(flaggedKey(roomId)) !== null) return;
    storage.setItem(flaggedKey(roomId), category);
  } catch {
  }
}

export function markFlagged(roomId: string, category: SensitiveCategory, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  flagRoom(roomId, category, storage);
}

export function setFlagged(roomId: string, category: SensitiveCategory, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  flagRoom(roomId, category, storage);
}

export function flagSuperDuperRoom(roomId: string, category: SensitiveCategory, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  flagRoom(roomId, category, storage);
}

export function setSwitched(roomId: string, ref: SuperDuperSwitched, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  try {
    storage?.setItem(switchedKey(roomId), JSON.stringify(ref));
    storage?.removeItem(flaggedKey(roomId));
  } catch {
  }
}

export function setSwitchedRef(roomId: string, ref: SuperDuperSwitched, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  setSwitched(roomId, ref, storage);
}

function openSwitched(roomId: string | SuperDuperSwitched, maybeStorage?: SuperDuperStorage | null): void {
  const ref = typeof roomId === "string" ? readSwitched(roomId, maybeStorage ?? localStorageOrNull()) : roomId;
  if (ref === null) return;
  if (ref.kind === "invitation") openSuperDuperJoin(ref.link);
  else openSuperDuperConversation(ref);
}

export function openSwitchedConversation(roomIdOrRef: string | SuperDuperRef, storage: SuperDuperStorage | null = localStorageOrNull()): void {
  if (typeof roomIdOrRef !== "string") {
    openSuperDuperConversation(roomIdOrRef);
    return;
  }
  const ref = readSwitched(roomIdOrRef, storage);
  if (ref === null) return;
  if (ref.kind === "invitation") openSuperDuperJoin(ref.link);
  else openSuperDuperConversation(ref);
}

function QrCode({ text, label }: { text: string; label: string }) {
  const d = React.useMemo(() => {
    const grid = encodeQR(text, "raw", { ecc: "medium", border: 2 });
    const parts: string[] = [];
    grid.forEach((row, y) =>
      row.forEach((dark, x) => {
        if (dark) parts.push(`M${x} ${y}h1v1h-1z`);
      }),
    );
    return { path: parts.join(""), size: grid.length };
  }, [text]);
  return (
    <svg role="img" aria-label={label} viewBox={`0 0 ${d.size} ${d.size}`} className="size-44 shrink-0 rounded-md bg-white" shapeRendering="crispEdges">
      <path d={d.path} fill="#000" />
    </svg>
  );
}

function MakeInvitation({ active }: { active: boolean }) {
  const t = useT();
  const [link, setLink] = React.useState<string | null>(null);
  const [failed, setFailed] = React.useState(false);
  const [copied, setCopied] = React.useState(false);
  const [attempt, setAttempt] = React.useState(0);

  React.useEffect(() => {
    if (!active) {
      setLink(null);
      setCopied(false);
      setFailed(false);
      return;
    }
    let live = true;
    setLink(null);
    setFailed(false);
    superDuperSecureApi
      .invite()
      .then((answer) => {
        if (live) setLink(answer.link);
      })
      .catch(() => {
        if (live) setFailed(true);
      });
    return () => {
      live = false;
    };
  }, [active, attempt]);

  return (
    <div className="flex flex-col gap-3">
      <p className="text-[13px] leading-snug text-muted">{t("superDuperSecureMessaging.invitationLead")}</p>
      {link === null ? (
        failed ? (
          <>
            <p className="text-[13px] text-crit">{t("superDuperSecureMessaging.failed")}</p>
            <Button size="sm" variant="secondary" onClick={() => setAttempt((n) => n + 1)}>
              {t("chat.boot.retry")}
            </Button>
          </>
        ) : (
          <p className="flex items-center gap-2 text-[13px] text-muted">
            <Spinner size={16} />
            {t("superDuperSecureMessaging.loading")}
          </p>
        )
      ) : (
        <>
          <div className="flex flex-wrap items-start gap-4">
            <QrCode text={link} label={t("superDuperSecureMessaging.qr")} />
            <div className="min-w-[12rem] flex-1 space-y-3">
              <code className="block rounded-control border border-line bg-sunk px-3 py-2 font-mono text-[12px] break-all select-all">
                {link}
              </code>
              <Button
                size="sm"
                variant="secondary"
                className="gap-1.5"
                onClick={() => {
                  void copyText(link).then((done) => setCopied(done));
                }}
              >
                {copied ? t("superDuperSecureMessaging.copied") : t("superDuperSecureMessaging.copy")}
              </Button>
            </div>
          </div>
          <p className="text-[12.5px] leading-snug text-muted">{t("superDuperSecureMessaging.invitationOnce")}</p>
        </>
      )}
    </div>
  );
}

function UseInvitation({ active, initialLink, onConnected }: { active: boolean; initialLink: string; onConnected: () => void }) {
  const t = useT();
  const [link, setLink] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);

  React.useEffect(() => {
    if (active) {
      setLink(initialLink);
      setFailed(false);
    }
  }, [active, initialLink]);

  const connect = async (): Promise<void> => {
    const value = link.trim();
    if (value === "" || busy) return;
    setBusy(true);
    setFailed(false);
    try {
      await superDuperSecureApi.connect(value);
      setLink("");
      onConnected();
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        void connect();
      }}
    >
      <p className="text-[13px] leading-snug text-muted">{t("superDuperSecureMessaging.useInvitationLead")}</p>
      <Input
        value={link}
        onChange={(event) => setLink(event.target.value)}
        placeholder={t("superDuperSecureMessaging.pasteLink")}
        aria-label={t("superDuperSecureMessaging.pasteLink")}
        autoComplete="off"
        spellCheck={false}
      />
      <div className="flex items-center justify-end gap-2">
        {failed && <p className="mr-auto text-[12.5px] text-crit">{t("superDuperSecureMessaging.failed")}</p>}
        <Button type="submit" size="sm" disabled={busy || link.trim() === ""}>
          {busy && <Spinner size={14} />}
          {t("superDuperSecureMessaging.useInvitation")}
        </Button>
      </div>
    </form>
  );
}

function SuperDuperDialog({
  open,
  onOpenChange,
  tab,
  onTabChange,
  initialLink,
  onConnected,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  tab: "make" | "use";
  onTabChange: (tab: "make" | "use") => void;
  initialLink: string;
  onConnected: () => void;
}) {
  const t = useT();
  const id = React.useId();
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={`${id}-title`}>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("superDuperSecureMessaging.newChat")}</DialogTitle>
        <DialogDescription>{t("superDuperSecureMessaging.newChatLead")}</DialogDescription>
      </DialogHeader>
      <DialogBody>
        <Tabs value={tab} onValueChange={(value) => onTabChange(value === "use" ? "use" : "make")}>
          <TabsList className="w-full">
            <TabsTrigger value="make" className="flex-1">
              {t("superDuperSecureMessaging.makeInvitation")}
            </TabsTrigger>
            <TabsTrigger value="use" className="flex-1">
              {t("superDuperSecureMessaging.useInvitation")}
            </TabsTrigger>
          </TabsList>
          <TabsContent value="make">
            <MakeInvitation active={open && tab === "make"} />
          </TabsContent>
          <TabsContent value="use">
            <UseInvitation active={open && tab === "use"} initialLink={initialLink} onConnected={onConnected} />
          </TabsContent>
        </Tabs>
      </DialogBody>
    </Dialog>
  );
}

function mergeMessages(current: SuperDuperMessage[], incoming: SuperDuperMessage[]): SuperDuperMessage[] {
  const byId = new Map<number, SuperDuperMessage>();
  for (const message of current) byId.set(message.id, message);
  for (const message of incoming) byId.set(message.id, message);
  return [...byId.values()].sort((a, b) => a.id - b.id);
}

export function SuperDuperConversation({ chatRef, onBack }: { chatRef: SuperDuperRef; onBack?: () => void }) {
  const t = useT();
  const [messages, setMessages] = React.useState<SuperDuperMessage[]>([]);
  const [draft, setDraft] = React.useState("");
  const [sending, setSending] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const lastId = React.useRef<number | null>(null);
  const kind = chatRef.kind;
  const id = chatRef.id;

  React.useEffect(() => {
    setMessages([]);
    lastId.current = null;
    setFailed(false);
  }, [kind, id]);

  React.useEffect(() => {
    let live = true;
    let polling = false;
    const poll = async (): Promise<void> => {
      if (polling) return;
      polling = true;
      try {
        const incoming = await superDuperSecureApi.messages(kind, id, lastId.current);
        if (!live) return;
        if (incoming.length > 0) {
          setMessages((current) => mergeMessages(current, incoming));
          const highest = Math.max(...incoming.map((message) => message.id), lastId.current ?? -1);
          lastId.current = highest;
        }
        setFailed(false);
      } catch {
        if (live) setFailed(true);
      } finally {
        polling = false;
      }
    };
    void poll();
    const timer = window.setInterval(() => void poll(), 3000);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, [kind, id]);

  const send = async (): Promise<void> => {
    const text = draft.trim();
    if (text === "" || sending) return;
    setSending(true);
    setFailed(false);
    try {
      const sent = await superDuperSecureApi.send(kind, id, text);
      setDraft("");
      if (sent !== null) {
        setMessages((current) => mergeMessages(current, [sent]));
        lastId.current = Math.max(lastId.current ?? -1, sent.id);
      }
    } catch {
      setFailed(true);
    } finally {
      setSending(false);
    }
  };

  return (
    <section className="flex min-w-0 flex-1 flex-col" aria-label={t("superDuperSecureMessaging.title")}>
      <header className="flex h-14 shrink-0 items-center gap-2 border-b border-hair px-2 sm:px-4">
        {onBack !== undefined && (
          <Button variant="ghost" size="icon-sm" className="md:hidden" aria-label={t("chat.back")} onClick={onBack}>
            <KeylineIcon icon={ArrowLeft} className="size-4" />
          </Button>
        )}
        <KeylineIcon icon={ShieldLock} className="size-4 text-accent" aria-hidden="true" />
        <div className="min-w-0 flex-1">
          <p className="truncate text-[14.5px] font-semibold">{t("superDuperSecureMessaging.title")} · {t("superDuperSecureMessaging.badge")}</p>
        </div>
        <Badge variant="local">{t("superDuperSecureMessaging.badge")}</Badge>
      </header>
      <p className="shrink-0 border-b border-hair px-4 py-2 text-[12px] leading-snug text-muted">{t("superDuperSecureMessaging.guarantees")}</p>
      <ScrollArea className="min-h-0 flex-1 py-3">
        {messages.length === 0 ? (
          <Empty className="m-4 border-0">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <KeylineIcon icon={ShieldLock} strokeWidth={1.5} aria-hidden="true" />
              </EmptyMedia>
              <EmptyTitle>{t("superDuperSecureMessaging.emptyTitle")}</EmptyTitle>
              <EmptyDescription>{t("superDuperSecureMessaging.emptyLead")}</EmptyDescription>
            </EmptyHeader>
          </Empty>
        ) : (
          messages.map((message, index) => {
            const previous = messages[index - 1];
            const grouped = previous !== undefined && previous.mine === message.mine && (previous.from ?? "") === (message.from ?? "");
            const sender = message.from ?? "";
            return (
              <div key={message.id} className={cn("group flex gap-3 px-4 hover:bg-sunk/60", grouped ? "py-0.5" : "pt-3 pb-0.5")}>
                <div className="w-8 shrink-0" />
                <div className="min-w-0 flex-1">
                  {kind === "group" && sender.trim() !== "" && !grouped && <p className="text-[13.5px] font-semibold">{sender}</p>}
                  <p className="text-[14.5px] leading-snug whitespace-pre-wrap break-words">{message.text}</p>
                </div>
              </div>
            );
          })
        )}
      </ScrollArea>
      {failed && <p className="px-4 pb-1 text-[12px] text-crit">{t("superDuperSecureMessaging.failed")}</p>}
      <div className="border-t border-line bg-surface px-3 pt-2 pb-3">
        <div className="flex items-end gap-1">
          <Textarea
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            placeholder={t("superDuperSecureMessaging.placeholder")}
            aria-label={t("superDuperSecureMessaging.placeholder")}
            className="max-h-[33vh] min-h-9 flex-1 resize-none bg-ground text-[14.5px] leading-snug"
            onKeyDown={(event) => {
              if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
                event.preventDefault();
                void send();
              }
            }}
          />
          <Button variant="ghost" size="icon-sm" className="text-accent" aria-label={t("superDuperSecureMessaging.send")} title={t("superDuperSecureMessaging.send")} disabled={sending || draft.trim() === ""} onClick={() => void send()}>
            {sending ? <Spinner size={14} /> : <KeylineIcon icon={Send} className="size-4" />}
          </Button>
        </div>
      </div>
    </section>
  );
}

export const SuperDuperSecureConversation = SuperDuperConversation;

export function SuperDuperSecureList({ current = null }: { current?: SuperDuperRef | null }) {
  const t = useT();
  const suggestions = useSuperDuperSecure();
  const route = useSuperDuperRoute();
  const [chats, setChats] = React.useState<SuperDuperChat[] | null>(null);
  const [reloadKey, setReloadKey] = React.useState(0);
  const [dialogOpen, setDialogOpen] = React.useState(false);
  const [dialogTab, setDialogTab] = React.useState<"make" | "use">("make");
  const [dialogLink, setDialogLink] = React.useState("");
  const on = suggestions !== null;
  const activeRef = current ?? (route?.type === "conversation" ? { kind: route.kind, id: route.id } : null);

  React.useEffect(() => {
    if (!on) return;
    let live = true;
    superDuperSecureApi
      .chats()
      .then((list) => {
        if (live) setChats(list);
      })
      .catch(() => {
        if (live) setChats([]);
      });
    return () => {
      live = false;
    };
  }, [on, reloadKey]);

  React.useEffect(() => {
    if (route?.type !== "join") return;
    setDialogTab("use");
    setDialogLink(route.link);
    setDialogOpen(true);
  }, [route]);

  if (suggestions === null) return null;

  const openDialog = (tab: "make" | "use"): void => {
    setDialogTab(tab);
    setDialogLink("");
    setDialogOpen(true);
  };

  return (
    <>
      <section className="mt-3 first:mt-1" aria-label={t("superDuperSecureMessaging.title")}>
        <div className="flex items-center justify-between px-2 pb-1">
          <h2 className="flex min-w-0 items-center gap-1.5 text-[11.5px] font-semibold tracking-wide text-faint uppercase">
            <KeylineIcon icon={ShieldLock} className="size-3.5" aria-hidden="true" />
            <span className="truncate">{t("superDuperSecureMessaging.title")}</span>
          </h2>
          <span className="flex items-center gap-1">
            <Badge variant="local" className="normal-case">{t("superDuperSecureMessaging.badge")}</Badge>
            <Button variant="ghost" size="icon-sm" aria-label={t("superDuperSecureMessaging.newChat")} title={t("superDuperSecureMessaging.newChat")} onClick={() => openDialog("make")}>
              <KeylineIcon icon={Plus} className="size-4" />
            </Button>
          </span>
        </div>
        {chats === null ? (
          <p className="flex items-center gap-2 px-2 py-1 text-[12.5px] text-muted">
            <Spinner size={14} />
            {t("superDuperSecureMessaging.loading")}
          </p>
        ) : chats.length === 0 ? (
          <p className="px-2 py-1 text-[12.5px] text-faint">{t("superDuperSecureMessaging.noChats")}</p>
        ) : (
          <ul className="flex flex-col gap-0.5">
            {chats.map((chat) => {
              const active = activeRef?.kind === chat.kind && activeRef.id === chat.id;
              return (
                <li key={`${chat.kind}-${chat.id}`}>
                  <button
                    type="button"
                    onClick={() => openSuperDuperConversation({ kind: chat.kind, id: chat.id })}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "flex w-full items-center gap-2.5 rounded-control px-2 py-1.5 text-left",
                      active ? "bg-accent-wash text-accent" : "text-ink hover:bg-sunk",
                    )}
                  >
                    <KeylineIcon icon={chat.kind === "group" ? Users : MessageSquare} className="size-4 shrink-0 text-muted" aria-hidden="true" />
                    <span className="min-w-0 flex-1">
                      <span className="block truncate text-[13.5px] font-medium">{chat.name}</span>
                    </span>
                    <KeylineIcon icon={ShieldLock} className="size-3.5 shrink-0 text-ok" aria-hidden="true" />
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>
      <SuperDuperDialog
        open={dialogOpen}
        onOpenChange={setDialogOpen}
        tab={dialogTab}
        onTabChange={setDialogTab}
        initialLink={dialogLink}
        onConnected={() => {
          setDialogOpen(false);
          setReloadKey((n) => n + 1);
        }}
      />
    </>
  );
}

export const SuperDuperSecureSection = SuperDuperSecureList;

export function openSwitchedSuperDuper(roomId: string): void {
  openSwitched(roomId);
}
