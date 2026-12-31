import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import {
  CryptoEvent,
  type ShowSasCallbacks,
  type VerificationRequest,
  VerificationPhase,
  VerificationRequestEvent,
  VerifierEvent,
} from "matrix-js-sdk/lib/crypto-api";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { PasskeyWay } from "./keys/passkey-way";
import type { ChatKeysState } from "./keys/use-chat-keys";
import { Hint } from "@/components/hint";

/* The Message keys dialog: the passkey (keys/passkey-way.tsx), the person's
 * devices, and verifying a device by comparing emoji. */

export type Trust = "loading" | "new" | "unverified" | "ready";

/** Where this device stands. Re-read when the crypto says something changed. */
export function useTrust(client: MatrixClient): [Trust, () => void] {
  const [trust, setTrust] = React.useState<Trust>("loading");
  const [tick, setTick] = React.useState(0);
  const recheck = React.useCallback(() => setTick((n) => n + 1), []);
  React.useEffect(() => {
    const crypto = client.getCrypto();
    if (crypto === undefined) return;
    let live = true;
    (async () => {
      const me = client.getSafeUserId();
      const has = await crypto.userHasCrossSigningKeys(me, true);
      if (!has) return "new" as const;
      const status = await crypto.getDeviceVerificationStatus(me, client.getDeviceId() ?? "");
      return status?.crossSigningVerified === true ? ("ready" as const) : ("unverified" as const);
    })()
      .then((found) => live && setTrust(found))
      .catch(() => live && setTrust("unverified"));
    const changed = (): void => recheck();
    client.on(CryptoEvent.UserTrustStatusChanged, changed);
    client.on(CryptoEvent.KeysChanged, changed);
    return () => {
      live = false;
      client.off(CryptoEvent.UserTrustStatusChanged, changed);
      client.off(CryptoEvent.KeysChanged, changed);
    };
  }, [client, tick, recheck]);
  return [trust, recheck];
}

interface DeviceRow {
  id: string;
  name: string;
  verified: boolean;
}

/** This person's devices, and whether each is verified. */
function Devices({ client, onVerify }: { client: MatrixClient; onVerify: (request: VerificationRequest) => void }) {
  const t = useT();
  const [rows, setRows] = React.useState<DeviceRow[] | null>(null);
  React.useEffect(() => {
    const crypto = client.getCrypto();
    if (crypto === undefined) return;
    let live = true;
    const me = client.getSafeUserId();
    (async () => {
      const map = await crypto.getUserDeviceInfo([me], true);
      const out: DeviceRow[] = [];
      for (const device of map.get(me)?.values() ?? []) {
        const status = await crypto.getDeviceVerificationStatus(me, device.deviceId);
        out.push({ id: device.deviceId, name: device.displayName ?? device.deviceId, verified: status?.crossSigningVerified === true });
      }
      return out;
    })()
      .then((found) => live && setRows(found))
      .catch(() => live && setRows([]));
    return () => {
      live = false;
    };
  }, [client]);
  if (rows === null) return <Spinner size={16} />;
  return (
    <ul className="flex flex-col divide-y divide-hair rounded-control border border-hair">
      {rows.map((row) => (
        <li key={row.id} className="flex items-center gap-2 px-3 py-2">
          <span className="min-w-0 flex-1">
            <Hint text={row.id}><span className="block truncate text-[13px] font-medium">
              {row.name}
              {row.id === client.getDeviceId() ? ` · ${t("chat.security.thisDevice")}` : ""}
            </span></Hint>
          </span>
          <span className={cn("text-[12px] font-medium", row.verified ? "text-ok" : "text-warn")}>
            {row.verified ? t("chat.security.verified") : t("chat.security.notVerified")}
          </span>
          {!row.verified && row.id !== client.getDeviceId() && (
            <Button
              size="xs"
              variant="secondary"
              onClick={() => {
                void client
                  .getCrypto()
                  ?.requestDeviceVerification(client.getSafeUserId(), row.id)
                  .then(onVerify);
              }}
            >
              {t("chat.security.verify")}
            </Button>
          )}
        </li>
      ))}
    </ul>
  );
}

export interface SecurityDialogProps {
  client: MatrixClient;
  chatKeys: ChatKeysState;
  trust: Trust;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onChanged: () => void;
  onVerify: (request: VerificationRequest) => void;
}

export function SecurityDialog({ client, chatKeys, trust, open, onOpenChange, onChanged, onVerify }: SecurityDialogProps) {
  const t = useT();
  const done = (): void => {
    onChanged();
    onOpenChange(false);
  };
  const otherDevice = (): void => {
    const asked = client.getCrypto()?.requestOwnUserVerification();
    asked
      ?.then((request) => {
        onOpenChange(false);
        onVerify(request);
      })
      .catch((error: unknown) => toast.error(t("chat.security.verifyFailed"), String(error), { help: "chat" }));
  };
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy="chat-security" dialogClassName="w-[min(30rem,calc(100vw-2rem))]">
      <DialogHeader>
        <DialogTitle id="chat-security">{t("chat.security.title")}</DialogTitle>
        <DialogDescription>
          {trust === "ready" ? t("chat.security.readyLead") : trust === "new" ? t("chat.security.newLead") : t("chat.security.unverifiedLead")}
        </DialogDescription>
      </DialogHeader>
      {open && trust !== "loading" && <PasskeyWay state={chatKeys} unlocked={trust === "ready"} onDone={done} onOtherDevice={otherDevice} />}
      {open && trust === "ready" && (
        <DialogBody className="flex flex-col gap-3">
          <Devices
            client={client}
            onVerify={(request) => {
              onOpenChange(false);
              onVerify(request);
            }}
          />
        </DialogBody>
      )}
      {open && trust === "ready" && (
        <DialogFooter>
          <Button variant="secondary" onClick={() => onOpenChange(false)}>
            {t("chat.dialog.close")}
          </Button>
        </DialogFooter>
      )}
      {open && trust === "loading" && (
        <DialogBody className="flex justify-center">
          <Spinner size={18} />
        </DialogBody>
      )}
    </Dialog>
  );
}

/** A verification in progress, either side: accept, compare emoji, done. */
export function VerificationDialog({ request, onClose }: { request: VerificationRequest | null; onClose: () => void }) {
  const t = useT();
  const [, setTick] = React.useState(0);
  const [sas, setSas] = React.useState<ShowSasCallbacks | null>(null);
  const hooked = React.useRef<unknown>(null);

  React.useEffect(() => {
    if (request === null) return;
    setSas(null);
    hooked.current = null;
    const changed = (): void => {
      setTick((n) => n + 1);
      const verifier = request.verifier;
      if (verifier !== undefined && hooked.current !== verifier) {
        hooked.current = verifier;
        verifier.on(VerifierEvent.ShowSas, setSas);
        const shown = verifier.getShowSasCallbacks();
        if (shown !== null) setSas(shown);
        verifier.verify().catch(() => undefined);
      }
    };
    request.on(VerificationRequestEvent.Change, changed);
    changed();
    return () => {
      request.off(VerificationRequestEvent.Change, changed);
    };
  }, [request]);

  if (request === null) return null;
  const phase = request.phase;
  const close = (): void => {
    if (phase !== VerificationPhase.Done && phase !== VerificationPhase.Cancelled) void request.cancel().catch(() => undefined);
    onClose();
  };

  let body: React.ReactNode;
  let footer: React.ReactNode = null;
  if (phase === VerificationPhase.Requested && !request.initiatedByMe) {
    body = <p>{t("chat.verify.incoming", { device: request.otherDeviceId ?? "" })}</p>;
    footer = (
      <>
        <Button variant="ghost" onClick={close}>
          {t("chat.verify.decline")}
        </Button>
        <Button onClick={() => void request.accept()}>{t("chat.verify.accept")}</Button>
      </>
    );
  } else if (phase === VerificationPhase.Requested || phase === VerificationPhase.Unsent) {
    body = (
      <p className="flex items-center gap-2">
        <Spinner size={14} />
        {t("chat.verify.waiting")}
      </p>
    );
  } else if (phase === VerificationPhase.Ready) {
    body = <p>{t("chat.verify.ready")}</p>;
    footer = (
      <Button
        onClick={() => {
          request.startVerification("m.sas.v1").catch(() => undefined);
        }}
      >
        {t("chat.verify.emoji")}
      </Button>
    );
  } else if (phase === VerificationPhase.Started) {
    const emoji = sas?.sas.emoji;
    body =
      emoji === undefined ? (
        <p className="flex items-center gap-2">
          <Spinner size={14} />
          {t("chat.verify.waiting")}
        </p>
      ) : (
        <div className="flex flex-col gap-3">
          <p>{t("chat.verify.compare")}</p>
          <ul className="grid grid-cols-4 gap-2 sm:grid-cols-7" data-testid="sas-emoji">
            {emoji.map(([symbol, name]) => (
              <li key={name} className="flex flex-col items-center gap-1 rounded-control bg-sunk p-2">
                <span className="text-2xl">{symbol}</span>
                <span className="text-[11px] text-ink">{name}</span>
              </li>
            ))}
          </ul>
        </div>
      );
    if (sas !== null)
      footer = (
        <>
          <Button variant="ghost" onClick={() => sas.mismatch()}>
            {t("chat.verify.mismatch")}
          </Button>
          <Button onClick={() => void sas.confirm()}>{t("chat.verify.match")}</Button>
        </>
      );
  } else if (phase === VerificationPhase.Done) {
    body = <p className="text-ok">{t("chat.verify.done")}</p>;
    footer = <Button onClick={onClose}>{t("chat.dialog.close")}</Button>;
  } else {
    body = <p className="text-ink">{t("chat.verify.cancelled")}</p>;
    footer = <Button onClick={onClose}>{t("chat.dialog.close")}</Button>;
  }

  return (
    <Dialog open onOpenChange={(open) => !open && close()} labelledBy="chat-verify" dialogClassName="w-[min(32rem,calc(100vw-2rem))]">
      <DialogHeader>
        <DialogTitle id="chat-verify">{t("chat.verify.title")}</DialogTitle>
      </DialogHeader>
      <DialogBody className="text-[13.5px]">{body}</DialogBody>
      {footer !== null && <DialogFooter>{footer}</DialogFooter>}
    </Dialog>
  );
}
