import * as React from "react";
import { Navigate, Route, Routes, useLocation, useParams } from "react-router-dom";
import { DisplayMenu } from "@/components/preferences-menu";
import { PersonAvatar } from "@/components/person";
import { PersonMenu } from "@/components/person-menu";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { t as translate } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { paintOwnAccent, paintOwnLook } from "@/lib/look";
import { chatServerOf, chatToken, dropChatToken, git, GitError, matrixSignIn, whenSignedOut, type User } from "./api";
import { GitRepoNav } from "./nav";
import { ErrorAlert, failed, Loading, NotFound } from "./parts";
import { BranchesView, CommitsView } from "./history";
import { CodeView } from "./code";
import { CompareView } from "./compare";
import { PullView } from "./pull";
import { PullsView } from "./pulls";
import { RepoList } from "./repos";
import { FacesProvider, MeContext, useFaceBook, useFaces, useLoad, VisitorContext } from "./store";
import { SettingsView } from "./settings";
import { tracker } from "./tracker/api";
import { IssuesRoot, TrackerProvider } from "./tracker/screen";
import { useTracker } from "./tracker/store";
import { WorktreesView } from "./worktrees";
import { gp, gitPathname } from "./paths";

/* LosOS Git at /git/: the person's repositories in the browser. The list
 * of repositories, and per repository its code, pull requests with their
 * review, history, branches and the worktrees that push to it, and the
 * issues of every repository and project at /git/issues (tracker/). Its data is
 * LosOS Git's own API at /git/api/v1/, which nginx names the person to
 * when they are signed in to LosOS Login (modules/containers.nix). Someone
 * who is not is a visitor: they read the public repositories and get a
 * Sign in button. With `losos.git.site.requireSignIn` nginx sends them to
 * LosOS Login before the page loads.
 *
 * Someone of another box signs in with their chat address instead: this
 * page sends them to their own box's chat (`/chat/vouch`), which asks
 * them, and comes back here with a token their chat server vouches for
 * (`#chat-token=…&chat-server=…`). LosOS Git checks it with that server and
 * hands back a token of its own (backend/src/forge/matrix.rs). */

/* LosOS Git as a lazy screen of the main SPA at /git (src/App.tsx), inside
 * the same shell: no document, no router, no toaster and no right-click
 * host of its own. Routes below are nested under `<Route path="/git/*">`;
 * every link is `/git`-prefixed (paths.ts `gp`). */
export function GitApp() {
  return <GitShell />;
}

function GitShell() {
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
          // The token is gone (taken back, or the account removed).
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
  // The issues lay a list and an issue side by side, as Mail does: they
  // take the width of the screen. `pathname` names the address on the box;
  // Git's own paths drop the `/git` base.
  const local = gitPathname(useLocation().pathname);
  const wide = local.startsWith("/issues");

  return (
    <MeContext.Provider value={me}>
      <VisitorContext.Provider value={visitor}>
        <FacesProvider value={faces}>
          <TrackerProvider>
          <div className="text-ink">
            {signedOut ? (
              <SignedOut />
            ) : (
              <div className={cn("mx-auto w-full px-4 pt-5 pb-12 sm:px-6", wide ? "max-w-[100rem]" : "max-w-6xl")}>
                {visitor && <GitVisitorBar />}
                {me?.matrix_id ? <GitGuestBar me={me} /> : null}
                <GitRepoNav />
                <main className="min-w-0">
                  <Routes>
                    <Route path="/" element={<RepoList />} />
                    <Route path="/issues/*" element={<IssuesRoot />} />
                    <Route path="/:owner/:repo/issues" element={<RepoIssues />} />
                    <Route path="/:owner/:repo" element={<CodeView />} />
                    <Route path="/:owner/:repo/tree/*" element={<CodeView />} />
                    <Route path="/:owner/:repo/blob/*" element={<CodeView file />} />
                    <Route path="/:owner/:repo/pulls" element={<PullsView />} />
                    <Route path="/:owner/:repo/pulls/:number" element={<PullView tab="conversation" />} />
                    <Route path="/:owner/:repo/pulls/:number/commits" element={<PullView tab="commits" />} />
                    <Route path="/:owner/:repo/pulls/:number/files" element={<PullView tab="files" />} />
                    <Route path="/:owner/:repo/compare" element={<CompareView />} />
                    <Route path="/:owner/:repo/commits" element={<CommitsView />} />
                    <Route path="/:owner/:repo/branches" element={<BranchesView />} />
                    <Route path="/:owner/:repo/worktrees" element={<WorktreesView />} />
                    <Route path="/:owner/:repo/settings" element={<SettingsView />} />
                    <Route path="*" element={<NotFound />} />
                  </Routes>
                </main>
              </div>
            )}
          </div>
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

/** Ask the person's own box who they are; it sends them back here. */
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

function GitVisitorBar() {
  const t = useT();
  const [asking, setAsking] = React.useState(false);
  return (
    <div className="mb-4 flex flex-wrap items-center gap-2">
      <DisplayMenu />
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

/* Someone of another box is signed in through Chat, not LosOS Login: the
 * main sidebar still names this box's person, so Git keeps a compact
 * identity here (appearance, sign out of the chat token). A person of
 * this box uses the shell's menu only. */
function GitGuestBar({ me }: { me: User }) {
  const faces = useFaces();
  const label = me.full_name || me.matrix_id || me.login;
  const signOut = React.useCallback(() => {
    dropChatToken();
    window.location.assign(`${window.location.origin}/git/`);
  }, []);
  return (
    <div className="mb-4 flex flex-wrap items-center justify-end gap-2">
      <DisplayMenu />
      <PersonMenu
        person={{
          label,
          tip: me.matrix_id ?? (me.email || me.login),
          avatar: <PersonAvatar person={faces(me.login)} size="xs" />,
        }}
        onSignOut={signOut}
      />
    </div>
  );
}

/** A repository's issues are its project's: found, or made on first ask
 *  by someone who may write the repository. */
function RepoIssues() {
  const t = useT();
  const { owner = "", repo = "" } = useParams();
  const { reloadHome } = useTracker();
  const project = useLoad((signal) => tracker.repoProject(owner, repo, signal), [owner, repo]);
  React.useEffect(() => {
    if (project.data !== null) reloadHome();
  }, [project.data, reloadHome]);
  if (project.data !== null) return <Navigate to={gp(`/issues/p/${project.data.key}`)} replace />;
  if (project.error !== null) {
    return project.error instanceof GitError && project.error.status === 404 ? (
      <Empty className="mt-10">
        <EmptyHeader>
          <EmptyTitle>{t("tracker.repo.none")}</EmptyTitle>
          <EmptyDescription>{t("tracker.repo.noneBody")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    ) : (
      <ErrorAlert error={project.error} />
    );
  }
  return <Loading rows={4} />;
}

function SignedOut() {
  const t = useT();
  return (
    <Empty className="mx-auto mt-16 min-h-72 max-w-lg">
      <EmptyHeader>
        <EmptyTitle>{t("git.signedOut.title")}</EmptyTitle>
        <EmptyDescription>{t("git.signedOut.body")}</EmptyDescription>
      </EmptyHeader>
      <Button onClick={() => window.location.reload()}>{t("git.signedOut.again")}</Button>
    </Empty>
  );
}
