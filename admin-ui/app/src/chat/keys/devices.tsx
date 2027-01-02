/* The person's devices in the Message keys dialog, each with whether it is
 * verified and a button to verify it. */

import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import type { VerificationRequest } from "matrix-js-sdk/lib/crypto-api";
import { Button } from "@/components/ui/button";
import { Hint } from "@/components/hint";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

interface DeviceRow {
  id: string;
  name: string;
  verified: boolean;
}

/** This person's devices, and whether each is verified. */
export function Devices({ client, onVerify }: { client: MatrixClient; onVerify: (request: VerificationRequest) => void }) {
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
