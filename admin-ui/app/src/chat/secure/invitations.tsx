/* Making a one-time invitation, and using one someone else made. */

import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { copyText } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { superDuperSecureApi } from "./api";
import { QrCode } from "./qr";

export function MakeInvitation({ active }: { active: boolean }) {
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
      <p className="text-sm font-medium text-ink">
        <Hint text={t("superDuperSecureMessaging.invitationLead")}>
          <span>{t("superDuperSecureMessaging.makeInvitation")}</span>
        </Hint>
      </p>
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

export function UseInvitation({ active, initialLink, onConnected }: { active: boolean; initialLink: string; onConnected: () => void }) {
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
      <p className="text-sm font-medium text-ink">
        <Hint text={t("superDuperSecureMessaging.useInvitationLead")}>
          <span>{t("superDuperSecureMessaging.useInvitation")}</span>
        </Hint>
      </p>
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
