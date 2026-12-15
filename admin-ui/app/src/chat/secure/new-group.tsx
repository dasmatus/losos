/* A new SimpleX group: a name in, the group's join link and QR code out.
 * Whoever opens the link joins as a member; the link can be used again. */

import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { copyText } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { superDuperSecureApi } from "./api";
import { QrCode } from "./qr";

export function NewGroup({ active, onMade }: { active: boolean; onMade: () => void }) {
  const t = useT();
  const [name, setName] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const [link, setLink] = React.useState<string | null>(null);
  const [copied, setCopied] = React.useState(false);

  React.useEffect(() => {
    if (active) return;
    setName("");
    setLink(null);
    setFailed(false);
    setCopied(false);
  }, [active]);

  const make = async (): Promise<void> => {
    const value = name.trim();
    if (value === "" || busy) return;
    setBusy(true);
    setFailed(false);
    try {
      const made = await superDuperSecureApi.group(value);
      setLink(made.link);
      onMade();
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };

  if (link !== null) {
    return (
      <div className="flex flex-col gap-3">
        <p className="text-sm font-medium text-ink">
          <Hint text={t("superDuperSecureMessaging.groupLinkLead")}>
            <span>{t("superDuperSecureMessaging.newGroup")}</span>
          </Hint>
        </p>
        <div className="flex flex-wrap items-start gap-4">
          <QrCode text={link} label={t("superDuperSecureMessaging.qr")} />
          <div className="min-w-[12rem] flex-1 space-y-3">
            <code className="block rounded-control border border-line bg-sunk px-3 py-2 font-mono text-[12px] break-all select-all">{link}</code>
            <Button size="sm" variant="secondary" onClick={() => void copyText(link).then(setCopied)}>
              {copied ? t("superDuperSecureMessaging.copied") : t("superDuperSecureMessaging.copy")}
            </Button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        void make();
      }}
    >
      <p className="text-sm font-medium text-ink">
        <Hint text={t("superDuperSecureMessaging.newGroupLead")}>
          <span>{t("superDuperSecureMessaging.newGroup")}</span>
        </Hint>
      </p>
      <Input
        value={name}
        maxLength={64}
        onChange={(event) => setName(event.target.value)}
        placeholder={t("superDuperSecureMessaging.groupName")}
        aria-label={t("superDuperSecureMessaging.groupName")}
        autoComplete="off"
      />
      <div className="flex items-center justify-end gap-2">
        {failed && <p className="mr-auto text-[12.5px] text-crit">{t("superDuperSecureMessaging.failed")}</p>}
        <Button type="submit" size="sm" disabled={busy || name.trim() === ""}>
          {busy && <Spinner size={14} />}
          {t("superDuperSecureMessaging.makeGroup")}
        </Button>
      </div>
    </form>
  );
}
