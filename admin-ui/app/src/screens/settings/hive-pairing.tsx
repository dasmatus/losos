import * as React from "react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { toast } from "@/components/ui/toast";
import { ApiError } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { pairHive, showHiveCode } from "./hive-api";
import { Group, Row, RowText } from "./rows";

/* Pairing two boxes (hivemind's pairing.rs): one shows a 20-character code,
 * the owner types it on the other with the first box's name. A code works
 * once, right or wrong, for ten minutes, so the shown one is dropped from
 * the page after that long. */

enum Span {
  CodeLife = 10 * 60_000,
}

/** "abcdefgh…" as "abcd efgh …": easier to read off one screen and type. */
function grouped(code: string): string {
  return code.replace(/(.{4})(?=.)/g, "$1 ");
}

function said(error: unknown): string {
  return error instanceof ApiError ? error.message : String(error);
}

export function HivePairing({ locked, onPaired }: { locked: boolean; onPaired: () => void }) {
  const t = useT();
  const addressId = React.useId();
  const codeId = React.useId();
  const [shown, setShown] = React.useState<string | null>(null);
  const [address, setAddress] = React.useState("");
  const [code, setCode] = React.useState("");
  const [busy, setBusy] = React.useState(false);

  React.useEffect(() => {
    if (shown === null) return;
    const timer = window.setTimeout(() => setShown(null), Span.CodeLife);
    return () => window.clearTimeout(timer);
  }, [shown]);

  const show = () => {
    setBusy(true);
    showHiveCode()
      .then(({ code: made }) => setShown(made))
      .catch((e: unknown) => toast.error(t("hive.pair.showFailed"), said(e), { help: "hivemind" }))
      .finally(() => setBusy(false));
  };

  const pair = (event: React.FormEvent) => {
    event.preventDefault();
    setBusy(true);
    pairHive(address, code)
      .then(({ name }) => {
        toast.done(t("hive.pair.done", { name }), undefined, { keep: true });
        setAddress("");
        setCode("");
        onPaired();
      })
      .catch((e: unknown) => toast.error(t("hive.pair.failed"), said(e), { help: "hivemind" }))
      .finally(() => setBusy(false));
  };

  return (
    <>
      <Group className="mt-3">
        <Row last>
          <RowText title={t("hive.pair.show")} hint={t("hive.pair.showHint")} />
          {shown === null ? (
            <Button size="sm" variant="secondary" disabled={locked || busy} onClick={show}>
              {t("hive.pair.showButton")}
            </Button>
          ) : (
            <code className="font-mono text-[15px] tracking-wide text-ink" data-testid="hive-code">
              {grouped(shown)}
            </code>
          )}
        </Row>
      </Group>
      <form className="mt-3" onSubmit={pair} data-testid="hive-pair">
        <Group>
          <Row>
            <RowText title={t("hive.pair.address")} hint={t("hive.pair.addressHint")} htmlFor={addressId} />
            <Input
              id={addressId}
              className="w-44 shrink-0 sm:w-[16rem]"
              value={address}
              placeholder="other-box.local"
              autoComplete="off"
              disabled={locked || busy}
              onChange={(event) => setAddress(event.target.value)}
            />
          </Row>
          <Row last>
            <RowText title={t("hive.pair.code")} htmlFor={codeId} />
            <div className="flex items-center gap-2">
              <Input
                id={codeId}
                className="w-32 font-mono sm:w-[16rem]"
                value={code}
                autoComplete="off"
                spellCheck={false}
                disabled={locked || busy}
                onChange={(event) => setCode(event.target.value)}
              />
              <Button type="submit" size="sm" disabled={locked || busy || address.trim() === "" || code.trim() === ""}>
                {t("hive.pair.button")}
              </Button>
            </div>
          </Row>
        </Group>
      </form>
    </>
  );
}
