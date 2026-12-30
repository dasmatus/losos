import * as React from "react";
import { PersonAvatar } from "@/components/person";
import { PersonMenu } from "@/components/person-menu";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { useSitePath } from "@/lib/site";
import { chatServerOf, dropChatToken, type User } from "./api";
import { useFaces, useMe, useVisitor } from "./store";

/* Who is signed in to LosOS Repos, at the foot of the shell's sidebar:
 * sign-in for a visitor, and the menu of someone of another box. */

/** LosOS Login, and back to this page once signed in. */
function signIn() {
  window.location.assign(`${window.location.origin}/auth/?rd=${encodeURIComponent(window.location.href)}`);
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
