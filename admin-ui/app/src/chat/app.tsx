import * as React from "react";
import { useNavigate } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import {
  ClientEvent,
  EventType,
  KnownMembership,
  type MatrixClient,
  type MatrixEvent,
  MatrixEventEvent,
  type Room,
  RoomEvent,
  SyncState,
} from "matrix-js-sdk";
import { CryptoEvent, type VerificationRequest } from "matrix-js-sdk/lib/crypto-api";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Hint } from "@/components/hint";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { recordNotification } from "@/lib/notification-center";
import { cn } from "@/lib/utils";
import { Avatar } from "./avatar";
import { callable, useCalls } from "./calls";
import { AnchorView, useHashAnchor } from "./anchor";
import { chatDocument } from "./document";
import { Composer } from "./composer";
import { failed, ImageViewer, InviteDialog, JoinDialog, NewRoomDialog, openDirect, RoomSettingsDialog, StartChatDialog } from "./dialogs";
import { readShare, ShareDialog } from "./cloud";
import { quickText, useQuickSend } from "./quick-send";
import { SensitivePopup } from "./secure/popup";
import type { SuperDuperRef } from "./secure/api";
import { SuperDuperConversation } from "./secure/conversation";
import { useSuperDuperRoute } from "./secure/route";
import { joinLinkedRoom, linkedCall, linkedRoom, withoutCall, withoutLink, withUserId } from "./links";
import { useDetailsOn } from "@/components/details";
import { isPresenting } from "@/lib/presenting";
import { blackOut } from "@/lib/sensitive";
import { directPartner, directRooms, isSpace, plainBody, ROOM_EVENTS, roomName, unread, useEmitted } from "./model";
import { type OpenPlace, placeHash, useChatPlace } from "./route";
import { useKeptConversations } from "./use-conversations";
import { RoomList } from "./room-list";
import { isStartNotice, liveCall } from "./rtc";
import { SecurityDialog, useTrust, VerificationDialog } from "./security";
import { KeysButton } from "./keys/keys-button";
import { useChatKeys } from "./keys/use-chat-keys";
import { ChatRefused, goSignIn, type Refusal, type Signed, session, signedNow, signedOutListeners } from "./session";
import { SuggestPill } from "./suggest";
import { RoomTimeline, type RowActions } from "./timeline";
import { ThreadPanel } from "./thread-panel";
import { ArrowLeft, Bell, Bot, Key, Lock, MessageSquare, Phone, Settings, UserPlus, Video } from "@keyline-icons/react";

/* LosOS Chat, a screen of the admin pages at /chat/ (App.tsx), beside their
 * sidebar, over the whole window as a document in LosOS Office is: one card
 * with the conversations and their threads beside the open one. On a phone
 * the card shows one column at a time. Conversations are found by name in
 * the search at the top of the sidebar (palette/chats.ts).
 *
 * The document has to be loaded at /chat/: nginx serves it there under
 * chat's own policy (modules/containers.nix), which adds 'wasm-unsafe-eval'
 * for the end-to-end crypto and blob: for decrypted media. The sidebar and
 * the palette link to it as a real navigation; anything that routes here
 * inside the page instead loads it again (chatDocument). */

type Boot = { state: "loading" } | { state: "ready"; signed: Signed } | { state: "refused"; why: Refusal; message: string };

export default function ChatScreen() {
  const t = useT();
  const navigate = useNavigate();
  const here = chatDocument();
  const [boot, setBoot] = React.useState<Boot>(() => {
    const now = signedNow();
    return now !== null ? { state: "ready", signed: now } : { state: "loading" };
  });
  const [attempt, setAttempt] = React.useState(0);
  // When each recent device was signed out, so a homeserver that refuses
  // every new device too does not get asked for one again and again.
  const signedOut = React.useRef<number[]>([]);

  React.useEffect(() => {
    if (!here) window.location.reload();
  }, [here]);

  React.useEffect(() => {
    const again = (): void => {
      const now = Date.now();
      const recent = [...signedOut.current.filter((at) => now - at < 60_000), now];
      signedOut.current = recent;
      if (recent.length >= 3) {
        signedOut.current = [];
        setBoot({ state: "refused", why: "broken", message: t("chat.boot.refusedAgain") });
        return;
      }
      setAttempt((n) => n + 1);
    };
    signedOutListeners.add(again);
    return () => {
      signedOutListeners.delete(again);
    };
  }, [t]);

  React.useEffect(() => {
    if (!here) return;
    let live = true;
    if (signedNow() === null) setBoot({ state: "loading" });
    session()
      .then((signed) => {
        if (live) setBoot({ state: "ready", signed });
      })
      .catch((error: unknown) => {
        if (!live) return;
        const why: Refusal = error instanceof ChatRefused ? error.why : "broken";
        if (why === "signIn") {
          goSignIn();
          return;
        }
        if (why === "off") {
          // Chat is not on this box now (sharing off): back to the overview.
          navigate("/", { replace: true });
          return;
        }
        setBoot({ state: "refused", why, message: error instanceof Error ? error.message : String(error) });
      });
    return () => {
      live = false;
    };
  }, [attempt, here, navigate]);

  // A box still starting chat answers again in a few seconds.
  React.useEffect(() => {
    if (boot.state !== "refused" || boot.why !== "starting") return;
    const handle = setTimeout(() => setAttempt((n) => n + 1), 3000);
    return () => clearTimeout(handle);
  }, [boot]);

  if (boot.state === "ready") {
    return (
      // Calls are held by the shell (calls-shell.tsx), so one outlives this screen.
      <ChatHome signed={boot.signed} />
    );
  }
  if (boot.state === "loading" || boot.why === "starting") {
    return (
      <div className="grid min-h-48 place-items-center text-muted">
        <p className="flex items-center gap-2 text-[13.5px]">
          <Spinner size={16} />
          {boot.state === "loading" ? t("chat.boot.loading") : t("chat.boot.starting")}
        </p>
      </div>
    );
  }
  return (
    <Empty>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <KeylineIcon icon={MessageSquare} strokeWidth={1.5} aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>{t(boot.why === "notForYou" ? "chat.boot.notForYouTitle" : "chat.boot.broken")}</EmptyTitle>
        {boot.why === "notForYou" && <EmptyDescription>{t("chat.boot.notForYou")}</EmptyDescription>}
      </EmptyHeader>
      {boot.why !== "notForYou" && (
        <Alert variant="crit" className="text-left">
          <AlertDescription>{boot.message}</AlertDescription>
        </Alert>
      )}
      <EmptyContent>
        {boot.why === "notForYou" ? (
          <Button onClick={goSignIn}>{t("chat.boot.signIn")}</Button>
        ) : (
          <Button variant="secondary" onClick={() => setAttempt((n) => n + 1)}>
            {t("chat.boot.retry")}
          </Button>
        )}
      </EmptyContent>
    </Empty>
  );
}

/** Desktop notifications for new messages while the tab is in the background. */
function useNotifications(client: MatrixClient, current: string | null): void {
  const t = useT();
  // A notification can show on a locked screen: no card numbers on it.
  const detailsOn = useDetailsOn();
  React.useEffect(() => {
    const me = client.getSafeUserId();
    const tell = (ev: MatrixEvent, room: Room | undefined): void => {
      if (room === undefined || ev.getSender() === me || ev.getType() !== EventType.RoomMessage) return;
      // A call rings on its own; its notice for other apps does not.
      if (isStartNotice(ev.getContent())) return;
      if (!document.hidden && room.roomId === current) return;
      if (client.getPushActionsForEvent(ev)?.notify !== true) return;
      const text = plainBody(ev.getContent());
      const body = isPresenting() ? t("privacy.notification.hidden") : (detailsOn ? blackOut(text) : text) || t("chat.reply.attachment");
      // The history keeps the message even when the browser denied desktop
      // notifications: someone else's message is still worth finding later.
      const recorded = recordNotification({
        title: t("notifications.person.message"),
        description: `${roomName(room)}: ${ev.sender?.name ?? ""}: ${body}`,
        source: "person",
        tone: "info",
      });
      // Do not disturb holds back the desktop alert too; the queued record
      // above is where the message waits until the owner looks at the bell.
      if (recorded.queued) return;
      if (typeof Notification === "undefined" || Notification.permission !== "granted") return;
      const note = new Notification(roomName(room), { body: `${ev.sender?.name ?? ""}: ${body}`, tag: room.roomId });
      note.onclick = () => {
        window.focus();
        window.location.hash = placeHash(room.roomId);
      };
    };
    const onTimeline = (ev: MatrixEvent, room: Room | undefined, toStart: boolean | undefined, _removed: boolean, data: { liveEvent?: boolean }): void => {
      if (toStart === true || data.liveEvent !== true) return;
      if (ev.isBeingDecrypted() || ev.getType() === EventType.RoomMessageEncrypted) {
        ev.once(MatrixEventEvent.Decrypted, () => tell(ev, room));
      } else {
        tell(ev, room);
      }
    };
    client.on(RoomEvent.Timeline, onTimeline);
    return () => {
      client.off(RoomEvent.Timeline, onTimeline);
    };
  }, [client, current, t, detailsOn]);
}

/** The page title carries the unread count while chat is on screen, so a
 *  background tab shows it. */
function useTitle(client: MatrixClient): void {
  const t = useT();
  const tick = useEmitted(client, ROOM_EVENTS);
  React.useEffect(() => {
    const before = document.title;
    return () => {
      document.title = before;
    };
  }, []);
  React.useEffect(() => {
    const total = client.getRooms().reduce((sum, room) => sum + (room.getMyMembership() === KnownMembership.Join ? unread(room).total : 0), 0);
    document.title = total > 0 ? `(${total}) ${t("chat.title")}` : t("chat.title");
  }, [client, tick, t]);
}

function ChatHome({ signed }: { signed: Signed }) {
  const t = useT();
  const { client } = signed;
  const me = client.getSafeUserId();
  const [{ room: current, thread }, setCurrent] = useChatPlace();
  const superDuperRoute = useSuperDuperRoute();
  const [anchorId, setAnchorId] = useHashAnchor();
  const [dialog, setDialog] = React.useState<"room" | "chat" | "join" | "invite" | "settings" | "security" | null>(null);
  const [verification, setVerification] = React.useState<VerificationRequest | null>(null);
  const [trust, recheck] = useTrust(client);
  const chatKeys = useChatKeys(signed, trust, recheck);
  const [syncState, setSyncState] = React.useState<SyncState | null>(client.getSyncState());
  const [notify, setNotify] = React.useState(typeof Notification !== "undefined" ? Notification.permission : "denied");
  useEmitted(client, ROOM_EVENTS);
  useNotifications(client, current);
  useTitle(client);
  useKeptConversations(signed);

  React.useEffect(() => {
    const onSync = (state: SyncState): void => setSyncState(state);
    const onRequest = (request: VerificationRequest): void => setVerification(request);
    client.on(ClientEvent.Sync, onSync);
    client.on(CryptoEvent.VerificationRequestReceived, onRequest);
    return () => {
      client.off(ClientEvent.Sync, onSync);
      client.off(CryptoEvent.VerificationRequestReceived, onRequest);
    };
  }, [client]);

  // `?with=<person>` from Contacts, Mail or Cloud opens the direct chat
  // with that person, made if there is none yet, and `&call=voice|video`
  // starts that call in it; `?share=<path>` from LosOS Cloud asks which
  // conversation gets the files.
  const navigate = useNavigate();
  const calls = useCalls();
  const linked = React.useRef(false);
  const ring = React.useRef<{ room: string; video: boolean; onlyJoin?: boolean } | null>(null);
  const [share, setShare] = React.useState<{ paths: string[]; text: string } | null>(null);
  const quickSend = useQuickSend(client, (error) => failed(t, error));
  React.useEffect(() => {
    if (linked.current) return;
    linked.current = true;
    const search = new URLSearchParams(window.location.search);
    const raw = search.get("with") ?? search.get("dm");
    const quick = quickText(search);
    const shared = quick === null ? readShare(search) : null;
    // `?join=<room>` from a LosOS Repos repository: that room, joined first.
    // With `&call=voice|video`, from the notice a call leaves for other
    // Matrix apps, the call going on there too.
    const joining = linkedRoom(window.location.search);
    if (joining !== null) {
      const video = linkedCall(window.location.search);
      navigate(withoutCall(withoutLink(window.location.href)), { replace: true });
      const open = (roomId: string): void => {
        if (video !== null) ring.current = { room: roomId, video, onlyJoin: true };
        setCurrent(roomId);
      };
      joinLinkedRoom(client, joining, open, (error) => failed(t, error));
      return;
    }
    if (raw === null && shared === null) return;
    const video = linkedCall(window.location.search);
    navigate(withoutCall(withoutLink(window.location.href)), { replace: true });
    if (shared !== null) setShare(shared);
    const userId = withUserId(raw, client.getDomain() ?? "");
    if (userId === null || userId === me) return;
    openDirect(client, userId)
      .then((roomId) => {
        if (video !== null) ring.current = { room: roomId, video };
        if (quick !== null) quickSend(roomId, quick);
        setCurrent(roomId);
      })
      .catch((error: unknown) => failed(t, error));
  }, [client, me, navigate, quickSend, setCurrent, t]);
  // Every render: a room just made reaches the client a sync later, and
  // calls are available once their session is up.
  React.useEffect(() => {
    const want = ring.current;
    if (want === null || !calls.available) return;
    const linkedRoom = client.getRoom(want.room);
    if (linkedRoom === null) return;
    ring.current = null;
    // A link to a call that is over opens the room and starts nothing.
    if (want.onlyJoin === true && liveCall(linkedRoom) === null) return;
    if (calls.active === null && callable(linkedRoom)) calls.start(linkedRoom, want.video);
  });

  const room = current !== null ? (client.getRoom(current) ?? null) : null;
  const superDuperConversation: SuperDuperRef | null =
    superDuperRoute?.type === "conversation" ? { kind: superDuperRoute.kind, id: superDuperRoute.id } : null;
  const anyConversation = room !== null || superDuperConversation !== null;

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <Card className="flex min-h-0 flex-1 overflow-hidden" data-chat-frame="">
        {anchorId !== null ? (
          <AnchorView onBack={() => setAnchorId(null)} />
        ) : (
          <>
            <section
              aria-label={t("chat.list.label")}
              className={cn("min-w-0 flex-1 flex-col md:flex md:w-72 md:flex-none md:border-r md:border-line lg:w-80", anyConversation ? "hidden" : "flex")}
            >
          <div className="flex h-14 shrink-0 items-center gap-1 border-b border-hair px-4">
            <Hint text={t("chat.summary", { id: me })}>
              <h1 className="min-w-0 flex-1 truncate text-[15px] font-semibold tracking-tight">{t("chat.list.label")}</h1>
            </Hint>
            {notify === "default" && (
              <Button variant="ghost" size="icon-sm" aria-label={t("chat.notify.ask")} title={t("chat.notify.ask")} onClick={() => void Notification.requestPermission().then(setNotify)}>
                <KeylineIcon icon={Bell} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              </Button>
            )}
            <Button variant="ghost" size="icon-sm" aria-label={t("chat.anchor.open")} title={t("chat.anchor.open")} onClick={() => setAnchorId("")}>
              <KeylineIcon icon={Bot} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </Button>
            <Button variant="ghost" size="icon-sm" aria-label={t("chat.security.title")} title={t("chat.security.title")} data-trust={trust} onClick={() => setDialog("security")}>
              <KeylineIcon icon={Key} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </Button>
          </div>
          <KeysButton state={chatKeys} trust={trust} onDialog={() => setDialog("security")} />
          {syncState === SyncState.Error || syncState === SyncState.Reconnecting ? (
            <p className="border-b border-hair bg-sunk px-4 py-1.5 text-[12.5px] text-warn">{t("chat.offline")}</p>
          ) : null}
          <RoomList
            client={client}
            current={current}
            thread={thread}
            onOpen={setCurrent}
            onNewRoom={() => setDialog("room")}
            onNewChat={() => setDialog("chat")}
            onJoin={() => setDialog("join")}
          />
        </section>
        {superDuperConversation !== null ? (
          <SuperDuperConversation
            key={`${superDuperConversation.kind}-${superDuperConversation.id}`}
            chatRef={superDuperConversation}
            onBack={() => setCurrent(null)}
          />
        ) : room !== null ? (
          <RoomView key={room.roomId} signed={signed} room={room} thread={thread} onOpen={setCurrent} onBack={() => setCurrent(null)} onDialog={setDialog} />
        ) : (
          <section className="hidden min-w-0 flex-1 items-center justify-center p-6 md:flex">
            <Empty className="border-0">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <KeylineIcon icon={MessageSquare} strokeWidth={1.5} aria-hidden="true" />
                </EmptyMedia>
                <EmptyTitle>{t("chat.empty.title")}</EmptyTitle>
                <EmptyDescription>{t("chat.empty.lead")}</EmptyDescription>
              </EmptyHeader>
            </Empty>
          </section>
        )}
          </>
        )}
      </Card>

      <NewRoomDialog client={client} open={dialog === "room"} onOpenChange={(o) => setDialog(o ? "room" : null)} onCreated={setCurrent} />
      <ShareDialog
        client={client}
        share={share}
        onClose={() => setShare(null)}
        onSent={(roomId) => {
          setShare(null);
          setCurrent(roomId);
        }}
      />
      <StartChatDialog client={client} open={dialog === "chat"} onOpenChange={(o) => setDialog(o ? "chat" : null)} onCreated={setCurrent} />
      <JoinDialog client={client} open={dialog === "join"} onOpenChange={(o) => setDialog(o ? "join" : null)} onJoined={setCurrent} />
      {room !== null && (
        <>
          <InviteDialog client={client} room={room} open={dialog === "invite"} onOpenChange={(o) => setDialog(o ? "invite" : null)} />
          <RoomSettingsDialog
            client={client}
            room={room}
            open={dialog === "settings"}
            onOpenChange={(o) => setDialog(o ? "settings" : null)}
            onLeft={() => setCurrent(null)}
            onInvite={() => setDialog("invite")}
          />
        </>
      )}
      <SecurityDialog
        client={client}
        chatKeys={chatKeys.keys}
        trust={trust}
        open={dialog === "security"}
        onOpenChange={(o) => setDialog(o ? "security" : null)}
        onChanged={recheck}
        onVerify={setVerification}
      />
      <VerificationDialog
        request={verification}
        onClose={() => {
          setVerification(null);
          recheck();
        }}
      />
    </div>
  );
}

function InvitedView({ client, room }: { client: MatrixClient; room: Room }) {
  const t = useT();
  const [busy, setBusy] = React.useState(false);
  const me = client.getSafeUserId();
  const inviter = room.getMember(me)?.events.member?.getSender() ?? "";
  const direct = room.getMember(me)?.events.member?.getContent()["is_direct"] === true;
  const accept = async (): Promise<void> => {
    setBusy(true);
    try {
      await client.joinRoom(room.roomId);
      if (direct && inviter !== "") {
        const content = { ...((client.getAccountData(EventType.Direct)?.getContent() ?? {}) as Record<string, string[]>) };
        content[inviter] = [...new Set([...(content[inviter] ?? []), room.roomId])];
        await client.setAccountData(EventType.Direct, content);
      }
    } finally {
      setBusy(false);
    }
  };
  return (
    <Empty className="flex-1">
      <EmptyHeader>
        <EmptyMedia>
          <Avatar client={client} id={room.roomId} name={roomName(room)} mxc={room.getMxcAvatarUrl()} size={64} />
        </EmptyMedia>
        <EmptyTitle>{roomName(room)}</EmptyTitle>
        <EmptyDescription>{t("chat.invite.youWere", { name: room.getMember(inviter)?.name ?? inviter })}</EmptyDescription>
      </EmptyHeader>
      <EmptyContent className="flex-row justify-center">
        <Button variant="ghost" disabled={busy} onClick={() => void client.leave(room.roomId)}>
          {t("chat.invite.decline")}
        </Button>
        <Button disabled={busy} onClick={() => void accept()}>
          {busy && <Spinner size={14} />}
          {t("chat.invite.accept")}
        </Button>
      </EmptyContent>
    </Empty>
  );
}

function RoomView({ signed, room, thread: wanted, onOpen, onBack, onDialog }: { signed: Signed; room: Room; thread: string | null; onOpen: OpenPlace; onBack: () => void; onDialog: (d: "invite" | "settings") => void }) {
  const t = useT();
  const { client } = signed;
  const me = client.getSafeUserId();
  useEmitted(room, [RoomEvent.Name, RoomEvent.MyMembership]);
  const calls = useCalls();
  const [replyTo, setReplyTo] = React.useState<MatrixEvent | null>(null);
  const [editing, setEditing] = React.useState<MatrixEvent | null>(null);
  const [image, setImage] = React.useState<string | null>(null);
  const [seed, setSeed] = React.useState<{ text: string; nonce: number } | null>(null);
  const [composerDraft, setComposerDraft] = React.useState("");
  const partner = directPartner(client, room, directRooms(client));
  const topic = room.currentState.getStateEvents(EventType.RoomTopic, "")?.getContent()["topic"];
  const encrypted = room.hasEncryptionStateEvent();
  const membership = room.getMyMembership();
  const thread = membership === KnownMembership.Join ? wanted : null;

  const actions: RowActions = {
    onReply: (ev) => {
      setEditing(null);
      setReplyTo(ev);
    },
    onEdit: (ev) => {
      setReplyTo(null);
      setEditing(ev);
    },
    onThread: (root) => onOpen(room.roomId, root),
    onOpenImage: setImage,
  };

  return (
    <>
      <section className={cn("flex min-w-0 flex-1 flex-col", thread !== null && "hidden")} aria-label={roomName(room)}>
        <header className="flex h-14 shrink-0 items-center gap-2 border-b border-hair px-2 sm:px-4">
          <Button variant="ghost" size="icon-sm" className="md:hidden" aria-label={t("chat.back")} onClick={onBack}>
            <KeylineIcon icon={ArrowLeft} className="size-4" />
          </Button>
          <Avatar client={client} id={partner ?? room.roomId} name={roomName(room)} mxc={room.getMxcAvatarUrl()} size={32} />
          <div className="min-w-0 flex-1">
            <p className="flex items-center gap-1.5 truncate text-[14.5px] font-semibold">
              {roomName(room)}
              {encrypted && (
                <span title={t("chat.room.encrypted")} aria-label={t("chat.room.encrypted")}>
                  <KeylineIcon icon={Lock} className="size-3.5 text-ok" />
                </span>
              )}
            </p>
            {typeof topic === "string" && topic !== "" && <p className="truncate text-[12px] text-muted">{topic}</p>}
          </div>
          {membership === KnownMembership.Join && (
            <>
              {calls.available && callable(room) && (
                <>
                  <Button variant="ghost" size="icon-sm" aria-label={t("chat.call.voice")} title={t("chat.call.voice")} disabled={calls.active !== null} onClick={() => calls.start(room, false)}>
                    <KeylineIcon icon={Phone} className="size-4" />
                  </Button>
                  <Button variant="ghost" size="icon-sm" aria-label={t("chat.call.video")} title={t("chat.call.video")} disabled={calls.active !== null} onClick={() => calls.start(room, true)}>
                    <KeylineIcon icon={Video} className="size-4" />
                  </Button>
                </>
              )}
              <Button variant="ghost" size="icon-sm" className="max-sm:hidden" aria-label={t("chat.settings.invite")} title={t("chat.settings.invite")} onClick={() => onDialog("invite")}>
                <KeylineIcon icon={UserPlus} className="size-4" />
              </Button>
              <Button variant="ghost" size="icon-sm" aria-label={t("chat.settings.open")} title={t("chat.settings.open")} onClick={() => onDialog("settings")}>
                <KeylineIcon icon={Settings} className="size-4" />
              </Button>
            </>
          )}
        </header>
        {membership === KnownMembership.Invite ? (
          <InvitedView client={client} room={room} />
        ) : (
          <>
            <RoomTimeline client={client} room={room} me={me} actions={actions} />
            <SuggestPill room={room} seed={(text) => setSeed({ text, nonce: Date.now() })} />
            <SensitivePopup client={client} room={room} draft={composerDraft} />
            <Composer
              client={client}
              room={room}
              replyTo={replyTo}
              editing={editing}
              onDone={() => {
                setReplyTo(null);
                setEditing(null);
              }}
              placeholder={t("chat.composer.placeholder", { room: roomName(room) })}
              seed={seed}
              onSeedApplied={() => setSeed(null)}
              onDraftChange={setComposerDraft}
            />
          </>
        )}
      </section>
      {thread !== null && (
        <ThreadPanel client={client} room={room} root={thread} me={me} actions={actions} onClose={() => onOpen(room.roomId)} />
      )}
      <ImageViewer url={image} onClose={() => setImage(null)} />
    </>
  );
}
