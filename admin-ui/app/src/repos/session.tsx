import * as React from "react";
import { useLocation } from "react-router-dom";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { PersonAvatar } from "@/components/person";
import { PersonMenu } from "@/components/person-menu";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import {
  SidebarGroup,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuIcon,
  SidebarMenuItem,
} from "@/components/ui/sidebar";
import { t as translate, type MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { paintOwnAccent, paintOwnLook } from "@/lib/look";
import { useSiteLink, useSitePath } from "@/lib/site";
import { cn } from "@/lib/utils";
import { chatServerOf, chatToken, dropChatToken, git, GitError, matrixSignIn, whenSignedOut, type User } from "./api";
import { failed } from "./parts";
import { gp, reposPathname } from "./paths";
import { FacesProvider, MeContext, useFaceBook, useFaces, useLoad, useMe, useVisitor, VisitorContext } from "./store";
import { TrackerProvider } from "./tracker/provider";
import { useTracker } from "./tracker/store";
import {
  Book,
  Bookmark,
  CircleUser,
  Code,
  Folder,
  GitBranch,
  GitCommitHorizontal,
  GitPullRequest,
  Inbox,
  Laptop,
  LibraryBig,
  ListTodo,
  Plus,
  Settings,
} from "@keyline-icons/react";

/* LosOS Repos's session, shared by the screen and the main sidebar.
 *
 * The screen used to draw its own bar ("LosOS Repos") and its own list of
 * places. Both live in the shell now: the places in the sidebar, and sign-in
 * for a visitor or someone of another box at the foot of that sidebar. The
 * providers sit above the shell so the sidebar and the screen read one
 * answer. */

const SignedOutContext = React.createContext(false);

export function useGitSignedOut(): boolean {
  return React.useContext(SignedOutContext);
}

export function GitSession({ children }: { children: React.ReactNode }) {
  const [me, setMe] = React.useState<User | null>(null);
  const [visitor, setVisitor] = React.useState(false);
  const [signedOut, setSignedOut] = React.useState(false);
  const signedIn = React.useRef(false);
  React.useEffect(() => {
    // A 401 after the person was signed in means the session ended; before
    // that, it is a visitor's every call to a page that needs an account.
    whenSignedOut(() => {
      if (signedIn.current) setSignedOut(true);
    });
    const controller = new AbortController();
    const vouched = vouchedHere();
    const who = vouched !== null ? matrixSignIn(vouched.token, vouched.server, vouched.name) : git.me(controller.signal);
    who.then(
      (u) => {
        signedIn.current = true;
        setMe(u);
        // Someone of this box sees the background they picked.
        if (!u.matrix_id) {
          void paintOwnLook();
          void paintOwnAccent();
        }
      },
      (e: unknown) => {
        if (controller.signal.aborted) return;
        if (vouched !== null) failed(translate("git.chatSignIn.failed"), e);
        if (e instanceof GitError && e.status === 401 && chatToken() !== null) {
          dropChatToken();
          window.location.reload();
          return;
        }
        if (e instanceof GitError && (e.status === 401 || vouched !== null)) setVisitor(true);
      },
    );
    return () => controller.abort();
  }, []);
  const faces = useFaceBook(me);
  return (
    <MeContext.Provider value={me}>
      <VisitorContext.Provider value={visitor}>
        <FacesProvider value={faces}>
          <TrackerProvider>
            <SignedOutContext.Provider value={signedOut}>{children}</SignedOutContext.Provider>
          </TrackerProvider>
        </FacesProvider>
      </VisitorContext.Provider>
    </MeContext.Provider>
  );
}

/** LosOS Login, and back to this page once signed in. */
function signIn() {
  window.location.assign(`${window.location.origin}/auth/?rd=${encodeURIComponent(window.location.href)}`);
}

/** What the person's own box sent back, once: the hash is cleared. */
function vouchedHere(): { token: string; server: string; name: string } | null {
  const hash = new URLSearchParams(window.location.hash.slice(1));
  const token = hash.get("chat-token");
  const server = hash.get("chat-server");
  if (token === null || server === null) return null;
  window.history.replaceState(null, "", `${window.location.pathname}${window.location.search}`);
  return { token, server, name: hash.get("chat-name") ?? "" };
}

function ChatSignIn({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const t = useT();
  const id = React.useId();
  const [address, setAddress] = React.useState("");
  const [error, setError] = React.useState<string | null>(null);
  React.useEffect(() => {
    if (open) {
      setAddress("");
      setError(null);
    }
  }, [open]);
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={`${id}-title`} dialogClassName="w-[min(30rem,calc(100vw-2rem))]">
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const server = chatServerOf(address);
          if (server === null) {
            setError(t("git.chatSignIn.bad"));
            return;
          }
          if (server === window.location.host) {
            signIn();
            return;
          }
          const back = `${window.location.origin}${window.location.pathname}`;
          window.location.assign(
            `https://${server}/chat/vouch?for=${encodeURIComponent(window.location.host)}&back=${encodeURIComponent(back)}`,
          );
        }}
      >
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t("git.chatSignIn.title")}</DialogTitle>
          <DialogDescription>{t("git.chatSignIn.body")}</DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-4">
          <Field invalid={error !== null}>
            <FieldLabel htmlFor={`${id}-address`}>{t("git.chatSignIn.address")}</FieldLabel>
            <Input
              id={`${id}-address`}
              value={address}
              onChange={(e) => {
                setAddress(e.target.value);
                setError(null);
              }}
              placeholder="@you:yourbox.local"
              autoComplete="username"
              autoCapitalize="none"
              spellCheck={false}
              autoFocus
              data-chat-address
            />
            {error !== null ? <FieldError>{error}</FieldError> : <FieldDescription>{t("git.chatSignIn.hint")}</FieldDescription>}
          </Field>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={() => onOpenChange(false)}>
            {t("git.cancel")}
          </Button>
          <Button type="submit" disabled={address.trim() === ""} data-chat-continue>
            {t("git.chatSignIn.go")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}

/** What the sidebar footer should add on /git. A person of this box keeps the shell menu. */
export function useGitChrome(): "visitor" | "matrix" | null {
  const path = useSitePath();
  const onGit = path === "/repos" || path.startsWith("/repos/");
  const me = useMe();
  const visitor = useVisitor();
  if (!onGit) return null;
  if (me?.matrix_id) return "matrix";
  if (visitor) return "visitor";
  return null;
}

/** Sign-in for a visitor, or the person menu for someone of another box.
 *  A person of this box already has the shell's own menu. `null` off /git. */
export function GitAccount() {
  const chrome = useGitChrome();
  const me = useMe();
  const t = useT();
  const [asking, setAsking] = React.useState(false);
  if (chrome === "matrix" && me !== null) return <MatrixMenu me={me} />;
  if (chrome !== "visitor") return null;
  return (
    <div className="flex flex-wrap items-center gap-1 group-data-[collapsible=icon]/sidebar:hidden">
      <Button variant="ghost" size="sm" onClick={() => setAsking(true)} data-chat-sign-in>
        {t("git.chatSignIn.open")}
      </Button>
      <Button size="sm" onClick={signIn} data-sign-in>
        {t("git.visitor.signIn")}
      </Button>
      <ChatSignIn open={asking} onOpenChange={setAsking} />
    </div>
  );
}

function MatrixMenu({ me }: { me: User }) {
  const faces = useFaces();
  const label = me.full_name || me.matrix_id || me.login;
  const signOut = React.useCallback(() => {
    dropChatToken();
    window.location.assign(`${window.location.origin}/git/`);
  }, []);
  return (
    <PersonMenu
      person={{
        label,
        tip: me.matrix_id ?? (me.email || me.login),
        avatar: <PersonAvatar person={faces(me.login)} size="xs" />,
      }}
      onSignOut={signOut}
      side="top"
      full
    />
  );
}

interface Place {
  to: string;
  label: MessageKey;
  icon: IconComponent;
  also?: string[];
}

function repoPlaces(base: string, admin: boolean): Place[] {
  const places: Place[] = [
    { to: base, label: "git.nav.code", icon: Code, also: [`${base}/tree`, `${base}/blob`] },
    { to: `${base}/issues`, label: "git.nav.issues", icon: ListTodo },
    { to: `${base}/pulls`, label: "git.nav.pulls", icon: GitPullRequest, also: [`${base}/compare`] },
    { to: `${base}/commits`, label: "git.nav.commits", icon: GitCommitHorizontal },
    { to: `${base}/branches`, label: "git.nav.branches", icon: GitBranch },
    { to: `${base}/worktrees`, label: "git.nav.worktrees", icon: Laptop },
  ];
  if (admin) places.push({ to: `${base}/settings`, label: "git.nav.settings", icon: Settings });
  return places;
}

/** LosOS Repos's places, in the main sidebar. Nothing off /git. */
export function GitNav() {
  const path = useSitePath();
  const onGit = path === "/repos" || path.startsWith("/repos/");
  if (!onGit) return null;
  return <GitPlaces />;
}

function GitPlaces() {
  const t = useT();
  const loc = useLocation();
  const pathname = reposPathname(loc.pathname);
  const search = loc.search;
  const visitor = useVisitor();
  const link = useSiteLink();
  const parts = pathname.split("/").filter((p) => p !== "");
  const inIssues = parts[0] === "issues";
  const inRepo = parts.length >= 2 && !inIssues;
  const base = inRepo ? `/${parts[0]}/${parts[1]}` : null;
  const repo = useLoad(
    (signal) => (inRepo ? git.repo(parts[0] ?? "", parts[1] ?? "", signal).catch(() => null) : Promise.resolve(null)),
    [parts[0], parts[1], inRepo],
  );
  const places = base === null ? [] : repoPlaces(base, repo.data?.permissions.admin === true);
  const lit = (p: Place) =>
    p.to === base
      ? pathname === base || (p.also ?? []).some((a) => pathname.startsWith(a))
      : pathname === p.to || pathname.startsWith(`${p.to}/`) || (p.also ?? []).some((a) => pathname.startsWith(a));

  const item = (to: string, label: string, icon: IconComponent, active: boolean, count?: number) => (
    <SidebarMenuItem key={to}>
      <SidebarMenuButton
        isActive={active}
        tooltip={label}
        render={link(gp(to), { "aria-current": active ? "page" : undefined })}
      >
        <SidebarMenuIcon active={active}>
          <KeylineIcon icon={icon} size={13} />
        </SidebarMenuIcon>
        <span className="min-w-0 flex-1 truncate group-data-[collapsible=icon]/sidebar:sr-only">{label}</span>
        {count !== undefined && count > 0 && (
          <span
            className="rounded-full bg-accent px-1.5 text-[11px] leading-4 font-medium text-surface tabular-nums group-data-[collapsible=icon]/sidebar:hidden"
            data-count
          >
            {count}
          </span>
        )}
      </SidebarMenuButton>
    </SidebarMenuItem>
  );

  return (
    <nav aria-label={t("git.nav.label")} className="mt-2">
      <SidebarMenu>
        {item("/", t("git.nav.repos"), Book, pathname === "/")}
        {visitor ? null : item("/issues", t("git.nav.issues"), ListTodo, false)}
      </SidebarMenu>
      {inIssues && <IssuePlaces pathname={pathname} search={search} item={item} />}
      {base !== null && (
        <SidebarGroup className="mt-2">
          <SidebarGroupLabel className="truncate">{parts[1]}</SidebarGroupLabel>
          <SidebarMenu>
            {places.map((p) => item(p.to, t(p.label), p.icon, lit(p) && places.find(lit) === p))}
            <SidebarMenuItem>
              <SidebarMenuButton tooltip={t("git.nav.wiki")} render={<a href={`/wiki${base}/`} data-repo-wiki />}>
                <SidebarMenuIcon>
                  <KeylineIcon icon={LibraryBig} size={13} />
                </SidebarMenuIcon>
                <span className="min-w-0 flex-1 truncate group-data-[collapsible=icon]/sidebar:sr-only">{t("git.nav.wiki")}</span>
              </SidebarMenuButton>
            </SidebarMenuItem>
          </SidebarMenu>
        </SidebarGroup>
      )}
    </nav>
  );
}

function IssuePlaces({
  pathname,
  search,
  item,
}: {
  pathname: string;
  search: string;
  item: (to: string, label: string, icon: IconComponent, active: boolean, count?: number) => React.ReactNode;
}) {
  const t = useT();
  const { home } = useTracker();
  const open = new URLSearchParams(search).get("open");
  const inProject = (key: string) => pathname.startsWith(`/issues/p/${key}`) || (open?.startsWith(`${key}-`) ?? false);
  return (
    <>
      <SidebarGroup className="mt-2">
        <SidebarGroupLabel>{t("git.nav.issues")}</SidebarGroupLabel>
        <SidebarMenu>
          {item("/issues/inbox", t("tracker.nav.inbox"), Inbox, pathname === "/issues/inbox", home?.unread)}
          {item("/issues", t("tracker.nav.mine"), CircleUser, pathname === "/issues" && open === null, home?.assigned)}
          {item("/issues/all", t("tracker.nav.all"), ListTodo, pathname === "/issues/all")}
        </SidebarMenu>
      </SidebarGroup>
      <SidebarGroup className="mt-2">
        <SidebarGroupLabel>{t("tracker.nav.projects")}</SidebarGroupLabel>
        <SidebarMenu>
          {(home?.projects ?? [])
            .filter((p) => !p.archived)
            .map((p) => item(`/issues/p/${p.key}`, p.name, Folder, inProject(p.key), p.counts?.open))}
          {item("/issues/new-project", t("tracker.project.new"), Plus, pathname === "/issues/new-project")}
        </SidebarMenu>
      </SidebarGroup>
      {(home?.views.length ?? 0) > 0 && (
        <SidebarGroup className={cn("mt-2")}>
          <SidebarGroupLabel>{t("tracker.nav.views")}</SidebarGroupLabel>
          <SidebarMenu>
            {(home?.views ?? []).map((v) => item(`/issues/views/${v.id}`, v.name, Bookmark, pathname === `/issues/views/${v.id}`))}
          </SidebarMenu>
        </SidebarGroup>
      )}
    </>
  );
}
