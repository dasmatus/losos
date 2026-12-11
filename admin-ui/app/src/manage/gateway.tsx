import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input, MonoInput } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Spinner } from "@/components/ui/progress";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import {
  ApiError,
  claimGateway,
  clearGatewayUplink,
  draftGatewaySettings,
  forgetGatewayBox,
  getGatewaySettings,
  isAbort,
  leaveGatewayCluster,
  setGatewayCluster,
  setGatewayUplink,
  type EdgeMarketSettings,
  type EdgeSettings,
  type GatewayCluster,
  type GatewayMainRow,
  type GatewaySettings,
} from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { Group, GroupCaption, GroupTitle, PaneSection, Row, RowText, StackRow } from "@/screens/settings/rows";
import { Alert as AlertIcon } from "@keyline-icons/react";

/* The gateway's own settings (edge/registrar/src/server/manage/gateway.rs).
 * A gateway has no console login and no SSH, so this page is the only place
 * its owner sets it up: who owns it (their signed settings), the hub it
 * relays through, and the boxes that enrolled on first contact. */

type State =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; settings: GatewaySettings };

function message(error: unknown): string {
  return error instanceof Error ? error.message : "";
}

export function GatewaySection() {
  const t = useT();
  const [state, setState] = React.useState<State>({ kind: "loading" });
  const [round, setRound] = React.useState(0);
  const reload = React.useCallback(() => setRound((n) => n + 1), []);

  React.useEffect(() => {
    const controller = new AbortController();
    getGatewaySettings({ signal: controller.signal })
      .then((settings) => setState({ kind: "ready", settings }))
      .catch((error: unknown) => {
        if (isAbort(error)) return;
        setState({ kind: "failed", message: message(error) });
      });
    return () => controller.abort();
  }, [round]);

  if (state.kind === "loading") {
    return (
      <PaneSection>
        <div className="flex items-center gap-2.5 text-[13px] text-muted">
          <Spinner size={16} label={t("manage.gateway.loading")} />
          {t("manage.gateway.loading")}
        </div>
      </PaneSection>
    );
  }
  if (state.kind === "failed") {
    // An edge older than these routes answers 404: show the boxes only.
    return null;
  }
  const { settings } = state;
  return (
    <>
      <PaneSection data-testid="gateway">
        <GroupTitle>{t("manage.gateway.title")}</GroupTitle>
        <Group>
          <Row>
            <RowText title={t("manage.gateway.name")} />
            <span className="text-[13px] text-muted">{settings.name}</span>
          </Row>
          {settings.passport !== null && <Passport passport={settings.passport} onClaimed={reload} />}
        </Group>
        <GroupCaption>{t("manage.gateway.noShell")}</GroupCaption>
      </PaneSection>
      {settings.edge != null && (
        <EdgeSettingsGroup edge={settings.edge} claimed={settings.passport?.claimed ?? false} />
      )}
      {settings.uplink !== null && <Uplink uplink={settings.uplink} onChange={reload} />}
      {settings.cluster != null && <Cluster joined={settings.cluster.joined} onChange={reload} />}
      {(settings.main ?? []).length > 0 && <MainCluster rows={settings.main ?? []} />}
      {settings.enrolled.length > 0 && <Enrolled ids={settings.enrolled} onChange={reload} />}
    </>
  );
}

// ── The owner ─────────────────────────────────────────────────────────────

function Passport({
  passport,
  onClaimed,
}: {
  passport: NonNullable<GatewaySettings["passport"]>;
  onClaimed: () => void;
}) {
  const t = useT();
  const [open, setOpen] = React.useState(false);
  return (
    <>
      <Row>
        <RowText
          title={t("manage.gateway.owner")}
          detail={
            passport.owner !== null
              ? t("manage.gateway.ownerDetail", { fingerprint: passport.owner.fingerprint })
              : t("manage.gateway.unclaimed")
          }
        />
        {passport.owner !== null ? (
          <span className="truncate text-[13px] text-muted">{passport.owner.userId}</span>
        ) : (
          <Badge variant="neutral">{t("manage.gateway.noOwner")}</Badge>
        )}
      </Row>
      <Row>
        <RowText title={t("manage.gateway.edgeKey")} detail={t("manage.gateway.edgeKeyDetail")} />
        <code className="max-w-[45%] truncate font-mono text-[12px] text-muted" title={passport.edgeKey}>
          {passport.edgeKey}
        </code>
      </Row>
      {open ? (
        <ClaimForm
          onDone={() => {
            setOpen(false);
            onClaimed();
          }}
          onCancel={() => setOpen(false)}
        />
      ) : (
        <Row last>
          <RowText
            title={passport.claimed ? t("manage.gateway.change") : t("manage.gateway.claim")}
            detail={t("manage.gateway.claimDetail")}
          />
          <Button size="sm" variant="secondary" onClick={() => setOpen(true)}>
            {passport.claimed ? t("manage.gateway.changeButton") : t("manage.gateway.claimButton")}
          </Button>
        </Row>
      )}
    </>
  );
}

/** The largest settings or signature file the form reads, matching the edge's
 *  own cap on the settings it accepts. */
const MAX_FILE = 64 * 1024;

function ClaimForm({ onDone, onCancel }: { onDone: () => void; onCancel: () => void }) {
  const t = useT();
  const settingsId = React.useId();
  const signatureId = React.useId();
  const settingsFileId = React.useId();
  const signatureFileId = React.useId();
  const [settings, setSettings] = React.useState("");
  const [signature, setSignature] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  /** Take a chosen file whole, so an owner uploads the settings and the
   *  detached signature without pasting either. */
  const readFile = async (file: File | undefined, set: (text: string) => void) => {
    if (file === undefined) return;
    if (file.size > MAX_FILE) {
      setProblem(t("manage.gateway.fileTooBig", { name: file.name }));
      return;
    }
    set(await file.text());
  };

  /** A hidden file input the label opens: paste stays, and the same content
   *  arrives as one upload. */
  const pickFile = (id: string, testid: string, set: (text: string) => void, accept: string) => (
    <label htmlFor={id} className="ml-2 cursor-pointer text-accent underline-offset-2 hover:underline">
      {t("manage.gateway.chooseFile")}
      <input
        id={id}
        type="file"
        hidden
        accept={accept}
        data-testid={testid}
        onChange={(event) => {
          void readFile(event.target.files?.[0], set);
          event.target.value = "";
        }}
      />
    </label>
  );

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setProblem(null);
    try {
      await claimGateway(settings.trim() + "\n", signature.trim() + "\n");
      toast.success(t("manage.gateway.accepted"), t("manage.gateway.acceptedDetail"));
      onDone();
    } catch (error) {
      if (error instanceof ApiError && error.status === 403) setProblem(t("manage.gateway.notOwner"));
      else setProblem(t("manage.gateway.refused", { message: message(error) }));
    } finally {
      setBusy(false);
    }
  };

  return (
    <StackRow last>
      <form className="flex flex-col gap-3" onSubmit={(event) => void submit(event)} noValidate>
        <div>
          <p className="mb-1.5 text-[13px]">
            <label htmlFor={settingsId} className="font-medium">
              {t("manage.gateway.settingsLabel")}
            </label>
            {pickFile(settingsFileId, "gateway-settings-file", setSettings, ".txt,.asc,.md,.json,text/plain,application/json")}
          </p>
          <Textarea
            id={settingsId}
            rows={5}
            spellCheck={false}
            className="font-mono text-[12px]"
            value={settings}
            onChange={(event) => setSettings(event.target.value)}
          />
        </div>
        <div>
          <p className="mb-1.5 text-[13px]">
            <label htmlFor={signatureId} className="font-medium">
              {t("manage.gateway.signatureLabel")}
            </label>
            {pickFile(signatureFileId, "gateway-signature-file", setSignature, ".txt,.asc,.sig,text/plain,application/pgp-signature")}
          </p>
          <Textarea
            id={signatureId}
            rows={4}
            spellCheck={false}
            className="font-mono text-[12px]"
            placeholder="-----BEGIN PGP SIGNATURE-----"
            value={signature}
            onChange={(event) => setSignature(event.target.value)}
          />
        </div>
        {problem !== null && (
          <p role="alert" className="text-[12.5px] leading-snug text-crit">
            {problem}
          </p>
        )}
        <div className="flex flex-wrap justify-end gap-2">
          <Button type="button" variant="ghost" onClick={onCancel} disabled={busy}>
            {t("manage.gateway.cancel")}
          </Button>
          <Button type="submit" disabled={busy || settings.trim() === "" || signature.trim() === ""}>
            {busy && <Spinner size={14} label={t("manage.gateway.save")} />}
            {t("manage.gateway.save")}
          </Button>
        </div>
      </form>
    </StackRow>
  );
}

interface EdgeFormState {
  heartbeat_ttl_secs: string;
  reconcile_interval_secs: string;
  fee_bps: string;
  coin_fee_limit_bps: string;
  offline_refund_after_secs: string;
  currency: string;
  return_url: string;
  direct_pay: "" | "true" | "false";
}

type EdgeNumKey =
  | "heartbeat_ttl_secs"
  | "reconcile_interval_secs"
  | "fee_bps"
  | "coin_fee_limit_bps"
  | "offline_refund_after_secs";

function numOrUndefined(value: string): number | undefined {
  if (value.trim() === "") return undefined;
  const n = Number(value);
  return Number.isFinite(n) ? n : undefined;
}

function strNum(value: number | undefined): string {
  return value === undefined ? "" : String(value);
}

function formFrom(measured: EdgeSettings): EdgeFormState {
  const m = measured.market ?? {};
  return {
    heartbeat_ttl_secs: strNum(measured.heartbeat_ttl_secs),
    reconcile_interval_secs: strNum(measured.reconcile_interval_secs),
    fee_bps: strNum(m.fee_bps),
    coin_fee_limit_bps: strNum(m.coin_fee_limit_bps),
    offline_refund_after_secs: strNum(m.offline_refund_after_secs),
    currency: m.currency ?? "",
    return_url: m.return_url ?? "",
    direct_pay: m.direct_pay === true ? "true" : m.direct_pay === false ? "false" : "",
  };
}

function payloadFrom(form: EdgeFormState): EdgeSettings {
  const edge: EdgeSettings = {};
  const heartbeat = numOrUndefined(form.heartbeat_ttl_secs);
  if (heartbeat !== undefined) edge.heartbeat_ttl_secs = heartbeat;
  const reconcile = numOrUndefined(form.reconcile_interval_secs);
  if (reconcile !== undefined) edge.reconcile_interval_secs = reconcile;
  const market: EdgeMarketSettings = {};
  const feeBps = numOrUndefined(form.fee_bps);
  if (feeBps !== undefined) market.fee_bps = feeBps;
  const coinFeeLimit = numOrUndefined(form.coin_fee_limit_bps);
  if (coinFeeLimit !== undefined) market.coin_fee_limit_bps = coinFeeLimit;
  const offlineRefund = numOrUndefined(form.offline_refund_after_secs);
  if (offlineRefund !== undefined) market.offline_refund_after_secs = offlineRefund;
  if (form.currency.trim() !== "") market.currency = form.currency.trim();
  if (form.return_url.trim() !== "") market.return_url = form.return_url.trim();
  if (form.direct_pay === "true") market.direct_pay = true;
  if (form.direct_pay === "false") market.direct_pay = false;
  if (Object.keys(market).length > 0) edge.market = market;
  return edge;
}

function EdgeSettingsGroup({
  edge,
  claimed,
}: {
  edge: NonNullable<GatewaySettings["edge"]>;
  claimed: boolean;
}) {
  const t = useT();
  const base = React.useId();
  const [form, setForm] = React.useState<EdgeFormState>(() => formFrom(edge.measured));
  const [draft, setDraft] = React.useState<string | null>(null);
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  React.useEffect(() => {
    setForm(formFrom(edge.measured));
  }, [edge.measured]);

  const set = (key: keyof EdgeFormState, value: string) => setForm((f) => ({ ...f, [key]: value }));

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setProblem(null);
    setDraft(null);
    try {
      const result = await draftGatewaySettings(payloadFrom(form));
      setDraft(result.settings);
    } catch (error) {
      setProblem(message(error));
    } finally {
      setBusy(false);
    }
  };

  const hint = (imageDefault: number | string | boolean | null): string =>
    imageDefault === null
      ? t("manage.edge.imageDefaultUnset")
      : t("manage.edge.imageDefault", { value: typeof imageDefault === "boolean" ? (imageDefault ? t("manage.edge.on") : t("manage.edge.off")) : imageDefault });

  const numField = (
    key: EdgeNumKey,
    label: string,
    imageDefault: number | null,
    bounds: { min?: number; max?: number } = {},
  ) => (
    <div>
      <label htmlFor={`${base}-${key}`} className="mb-1.5 block text-[13px] font-medium">
        {label}
      </label>
      <Input
        id={`${base}-${key}`}
        type="number"
        step={1}
        min={bounds.min}
        max={bounds.max}
        value={form[key]}
        autoComplete="off"
        onChange={(event) => set(key, event.target.value)}
        className="w-full"
      />
      <p className="mt-1 text-[12px] leading-snug text-muted">{hint(imageDefault)}</p>
    </div>
  );

  const textField = (key: "currency" | "return_url", label: string, imageDefault: string | null, placeholder?: string) => (
    <div>
      <label htmlFor={`${base}-${key}`} className="mb-1.5 block text-[13px] font-medium">
        {label}
      </label>
      <Input
        id={`${base}-${key}`}
        value={form[key]}
        autoComplete="off"
        spellCheck={false}
        placeholder={placeholder}
        onChange={(event) => set(key, event.target.value)}
        className="w-full"
      />
      <p className="mt-1 text-[12px] leading-snug text-muted">{hint(imageDefault)}</p>
    </div>
  );

  const marketDefaults = edge.defaults.market;

  return (
    <PaneSection data-testid="edge-settings">
      <GroupTitle hint={t("manage.edge.caption")}>{t("manage.edge.title")}</GroupTitle>
      <Group>
        {!claimed ? (
          <StackRow last>
            <p className="text-[13px] text-muted">{t("manage.edge.claimFirst")}</p>
          </StackRow>
        ) : (
          <StackRow last>
            <form className="flex flex-col gap-4" onSubmit={(event) => void submit(event)} noValidate>
              <p className="text-[12.5px] leading-snug text-muted">{t("manage.edge.intro")}</p>
              <div className="grid gap-3 sm:grid-cols-2">
                {numField("heartbeat_ttl_secs", t("manage.edge.heartbeatTtl"), edge.defaults.heartbeat_ttl_secs, {
                  min: 10,
                  max: 86_400,
                })}
                {numField(
                  "reconcile_interval_secs",
                  t("manage.edge.reconcileInterval"),
                  edge.defaults.reconcile_interval_secs,
                  { min: 5, max: 3_600 },
                )}
              </div>
              <fieldset className="rounded-control border border-line p-3">
                <legend className="px-1 text-[13px] font-medium">{t("manage.edge.marketTitle")}</legend>
                <p className="mb-3 text-[12px] leading-snug text-muted">{t("manage.edge.marketNote")}</p>
                <div className="grid gap-3 sm:grid-cols-2">
                  {numField("fee_bps", t("manage.edge.marketFeeBps"), marketDefaults.fee_bps, { min: 0, max: 1_000 })}
                  {numField("coin_fee_limit_bps", t("manage.edge.coinFeeLimit"), marketDefaults.coin_fee_limit_bps, {
                    min: 0,
                    max: 10_000,
                  })}
                  {numField("offline_refund_after_secs", t("manage.edge.offlineRefundAfter"), marketDefaults.offline_refund_after_secs, {
                    min: 3_600,
                    max: 30 * 86_400,
                  })}
                  {textField("currency", t("manage.edge.currency"), marketDefaults.currency, "eur")}
                  {textField("return_url", t("manage.edge.returnUrl"), marketDefaults.return_url, "https://shop.example/m")}
                  <div>
                    <label htmlFor={`${base}-direct_pay`} className="mb-1.5 block text-[13px] font-medium">
                      {t("manage.edge.directPay")}
                    </label>
                    <NativeSelect
                      id={`${base}-direct_pay`}
                      value={form.direct_pay}
                      onChange={(event) => set("direct_pay", event.target.value)}
                      className="w-full"
                    >
                      <NativeSelectOption value="">{hint(marketDefaults.direct_pay)}</NativeSelectOption>
                      <NativeSelectOption value="true">{t("manage.edge.on")}</NativeSelectOption>
                      <NativeSelectOption value="false">{t("manage.edge.off")}</NativeSelectOption>
                    </NativeSelect>
                  </div>
                </div>
              </fieldset>
              {problem !== null && (
                <p role="alert" className="text-[12.5px] leading-snug text-crit">
                  {problem}
                </p>
              )}
              {draft !== null && (
                <div data-testid="edge-settings-draft">
                  <p className="mb-1.5 text-[13px] font-medium">{t("manage.edge.draftTitle")}</p>
                  <Textarea
                    rows={14}
                    readOnly
                    spellCheck={false}
                    className="w-full font-mono text-[12px]"
                    value={draft}
                    aria-label={t("manage.edge.draftTitle")}
                  />
                  <p className="mt-1.5 text-[12px] leading-snug text-muted">{t("manage.edge.draftDetail")}</p>
                </div>
              )}
              <div className="flex flex-wrap justify-end gap-2">
                <Button type="submit" disabled={busy}>
                  {busy && <Spinner size={14} label={t("manage.edge.submit")} />}
                  {t("manage.edge.submit")}
                </Button>
              </div>
            </form>
          </StackRow>
        )}
      </Group>
      <GroupCaption>{t("manage.edge.caption")}</GroupCaption>
    </PaneSection>
  );
}

// ── The hub ───────────────────────────────────────────────────────────────

function Uplink({
  uplink,
  onChange,
}: {
  uplink: NonNullable<GatewaySettings["uplink"]>;
  onChange: () => void;
}) {
  const t = useT();
  const [editing, setEditing] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const set = uplink.set;

  const clear = async () => {
    setBusy(true);
    try {
      await clearGatewayUplink();
      toast.done(t("manage.uplink.cleared"));
      onChange();
    } catch (error) {
      toast.error(t("manage.uplink.failed"), message(error), { help: "index" });
    } finally {
      setBusy(false);
    }
  };

  return (
    <PaneSection data-testid="uplink">
      <GroupTitle>{t("manage.uplink.title")}</GroupTitle>
      <Group>
        {set === null ? (
          <Row last={!editing}>
            <RowText title={t("manage.uplink.none")} detail={t("manage.uplink.noneDetail")} />
            {!editing && (
              <Button size="sm" variant="secondary" onClick={() => setEditing(true)}>
                {t("manage.uplink.set")}
              </Button>
            )}
          </Row>
        ) : (
          <Row last={!editing}>
            <RowText
              title={t("manage.uplink.via", { id: set.id, registrar: set.registrarUrl })}
              detail={t("manage.uplink.relaying", { count: uplink.relaying })}
            />
            {!editing && (
              <div className="flex shrink-0 gap-2">
                <Button size="sm" variant="ghost" disabled={busy} onClick={() => void clear()}>
                  {t("manage.uplink.clear")}
                </Button>
                <Button size="sm" variant="secondary" disabled={busy} onClick={() => setEditing(true)}>
                  {t("manage.uplink.change")}
                </Button>
              </div>
            )}
          </Row>
        )}
        {editing && (
          <UplinkForm
            initial={set}
            onCancel={() => setEditing(false)}
            onSaved={() => {
              setEditing(false);
              onChange();
            }}
          />
        )}
      </Group>
      <GroupCaption>{t("manage.uplink.caption")}</GroupCaption>
    </PaneSection>
  );
}

function UplinkForm({
  initial,
  onCancel,
  onSaved,
}: {
  initial: { id: string; registrarUrl: string; tunnelEndpoint: string } | null;
  onCancel: () => void;
  onSaved: () => void;
}) {
  const t = useT();
  const base = React.useId();
  const [id, setId] = React.useState(initial?.id ?? "");
  const [registrarUrl, setRegistrarUrl] = React.useState(initial?.registrarUrl ?? "");
  const [tunnelEndpoint, setTunnelEndpoint] = React.useState(initial?.tunnelEndpoint ?? "");
  const [token, setToken] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setProblem(null);
    try {
      await setGatewayUplink({
        id: id.trim(),
        token: token.trim(),
        registrarUrl: registrarUrl.trim(),
        tunnelEndpoint: tunnelEndpoint.trim(),
      });
      toast.success(t("manage.uplink.saved"), t("manage.uplink.savedDetail"));
      onSaved();
    } catch (error) {
      setProblem(message(error));
    } finally {
      setBusy(false);
    }
  };

  const field = (
    key: string,
    label: string,
    value: string,
    set: (v: string) => void,
    options: { mono?: boolean; placeholder?: string } = {},
  ) => {
    const Field = options.mono === true ? MonoInput : Input;
    return (
      <div>
        <label htmlFor={`${base}-${key}`} className="mb-1.5 block text-[13px] font-medium">
          {label}
        </label>
        <Field
          id={`${base}-${key}`}
          value={value}
          autoComplete="off"
          spellCheck={false}
          placeholder={options.placeholder}
          onChange={(event) => set(event.target.value)}
          className="w-full"
        />
      </div>
    );
  };

  return (
    <StackRow last>
      <form className="grid gap-3 sm:grid-cols-2" onSubmit={(event) => void submit(event)} noValidate>
        {field("id", t("manage.uplink.id"), id, setId, { placeholder: "acme" })}
        {field("registrar", t("manage.uplink.registrar"), registrarUrl, setRegistrarUrl, {
          placeholder: "https://register.example.com",
        })}
        {field("tunnel", t("manage.uplink.endpoint"), tunnelEndpoint, setTunnelEndpoint, {
          placeholder: "relay.example.com:2333",
        })}
        {field("token", t("manage.uplink.token"), token, setToken, { mono: true })}
        {problem !== null && (
          <Alert variant="crit" className="sm:col-span-2">
            <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>{problem}</AlertDescription>
          </Alert>
        )}
        <div className="flex flex-wrap justify-end gap-2 sm:col-span-2">
          <Button type="button" variant="ghost" onClick={onCancel} disabled={busy}>
            {t("manage.gateway.cancel")}
          </Button>
          <Button
            type="submit"
            disabled={busy || id.trim() === "" || token.trim() === "" || registrarUrl.trim() === "" || tunnelEndpoint.trim() === ""}
          >
            {busy && <Spinner size={14} label={t("manage.gateway.save")} />}
            {t("manage.gateway.save")}
          </Button>
        </div>
      </form>
    </StackRow>
  );
}

// ── The secondary cluster ─────────────────────────────────────────────────

function Cluster({ joined, onChange }: { joined: GatewayCluster | null; onChange: () => void }) {
  const t = useT();
  const [form, setForm] = React.useState<"start" | "join" | null>(null);
  const [busy, setBusy] = React.useState(false);

  const leave = async () => {
    setBusy(true);
    try {
      await leaveGatewayCluster();
      toast.done(t("manage.cluster.left"), t("manage.cluster.leftDetail"));
      onChange();
    } catch (error) {
      toast.error(t("manage.cluster.failed"), message(error), { help: "index" });
    } finally {
      setBusy(false);
    }
  };

  return (
    <PaneSection data-testid="cluster">
      <GroupTitle>{t("manage.cluster.title")}</GroupTitle>
      <Group>
        {joined === null ? (
          <Row last={form === null}>
            <RowText title={t("manage.cluster.none")} detail={t("manage.cluster.noneDetail")} />
            {form === null && (
              <div className="flex shrink-0 gap-2">
                <Button size="sm" variant="ghost" onClick={() => setForm("join")}>
                  {t("manage.cluster.join")}
                </Button>
                <Button size="sm" variant="secondary" onClick={() => setForm("start")}>
                  {t("manage.cluster.start")}
                </Button>
              </div>
            )}
          </Row>
        ) : (
          <>
            <Row>
              <RowText
                title={t("manage.cluster.in", { name: joined.name })}
                detail={t("manage.cluster.member", { member: joined.member })}
              />
              <Button size="sm" variant="ghost" disabled={busy} onClick={() => void leave()}>
                {busy && <Spinner size={14} label={t("manage.cluster.leave")} />}
                {t("manage.cluster.leave")}
              </Button>
            </Row>
            {joined.gateways.map((g) => (
              <Row key={g.url} data-cluster-gateway={g.member}>
                <RowText title={g.member} detail={g.url} />
              </Row>
            ))}
            <StackRow last>
              <p className="mb-2 text-[13px] text-muted">{t("manage.cluster.addAnother")}</p>
              <dl className="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-[13px]" data-testid="cluster-join-line">
                <dt className="text-muted">{t("manage.cluster.name")}</dt>
                <dd>{joined.name}</dd>
                <dt className="text-muted">{t("manage.cluster.secret")}</dt>
                <dd className="break-all font-mono">{joined.secret}</dd>
                <dt className="text-muted">{t("manage.cluster.address")}</dt>
                <dd className="break-all">{joined.url}</dd>
              </dl>
            </StackRow>
          </>
        )}
        {joined === null && form !== null && (
          <ClusterForm
            joining={form === "join"}
            onCancel={() => setForm(null)}
            onSaved={() => {
              setForm(null);
              onChange();
            }}
          />
        )}
      </Group>
      <GroupCaption>{t("manage.cluster.caption")}</GroupCaption>
    </PaneSection>
  );
}

function ClusterForm({ joining, onCancel, onSaved }: { joining: boolean; onCancel: () => void; onSaved: () => void }) {
  const t = useT();
  const base = React.useId();
  const [name, setName] = React.useState("");
  const [secret, setSecret] = React.useState("");
  const [peer, setPeer] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setProblem(null);
    try {
      const joined = await setGatewayCluster(
        joining ? { name: name.trim(), secret: secret.trim(), peer: peer.trim() } : { name: name.trim() },
      );
      toast.success(
        t(joining ? "manage.cluster.joined" : "manage.cluster.started", { name: joined.name }),
        t("manage.cluster.syncs"),
      );
      onSaved();
    } catch (error) {
      setProblem(message(error));
    } finally {
      setBusy(false);
    }
  };

  const field = (key: string, label: string, value: string, set: (v: string) => void, mono = false, placeholder?: string) => {
    const Field = mono ? MonoInput : Input;
    return (
      <div>
        <label htmlFor={`${base}-${key}`} className="mb-1.5 block text-[13px] font-medium">
          {label}
        </label>
        <Field
          id={`${base}-${key}`}
          value={value}
          autoComplete="off"
          spellCheck={false}
          placeholder={placeholder}
          onChange={(event) => set(event.target.value)}
          className="w-full"
        />
      </div>
    );
  };

  const ready = name.trim() !== "" && (!joining || (secret.trim() !== "" && peer.trim() !== ""));
  return (
    <StackRow last>
      <form className="grid gap-3 sm:grid-cols-2" onSubmit={(event) => void submit(event)} noValidate>
        {field("name", t("manage.cluster.name"), name, setName, false, "office")}
        {joining && field("peer", t("manage.cluster.address"), peer, setPeer, false, "http://gw-a.local:8443")}
        {joining && <div className="sm:col-span-2">{field("secret", t("manage.cluster.secret"), secret, setSecret, true)}</div>}
        {problem !== null && (
          <Alert variant="crit" className="sm:col-span-2">
            <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertDescription>{problem}</AlertDescription>
          </Alert>
        )}
        <div className="flex flex-wrap justify-end gap-2 sm:col-span-2">
          <Button type="button" variant="ghost" onClick={onCancel} disabled={busy}>
            {t("manage.gateway.cancel")}
          </Button>
          <Button type="submit" disabled={busy || !ready}>
            {busy && <Spinner size={14} label={t("manage.gateway.save")} />}
            {t(joining ? "manage.cluster.join" : "manage.cluster.start")}
          </Button>
        </div>
      </form>
    </StackRow>
  );
}

// ── The main cluster ──────────────────────────────────────────────────────

function MainCluster({ rows }: { rows: GatewayMainRow[] }) {
  const t = useT();
  return (
    <PaneSection data-testid="main-cluster">
      <GroupTitle>{t("manage.main.title")}</GroupTitle>
      <Group>
        {rows.map((r, index) => (
          <Row key={`${r.site}/${r.gateway}`} last={index === rows.length - 1}>
            <RowText
              title={r.gateway === "" ? r.site : `${r.site} · ${r.gateway}`}
              detail={r.cluster !== null ? t("manage.main.inCluster", { cluster: r.cluster }) : undefined}
            />
            <span className="text-[13px] text-muted">{t("manage.main.boxes", { count: r.boxes })}</span>
          </Row>
        ))}
      </Group>
      <GroupCaption>{t("manage.main.caption")}</GroupCaption>
    </PaneSection>
  );
}

// ── Boxes that enrolled here ──────────────────────────────────────────────

function Enrolled({ ids, onChange }: { ids: string[]; onChange: () => void }) {
  const t = useT();
  const [busy, setBusy] = React.useState<string | null>(null);
  const forget = async (id: string) => {
    setBusy(id);
    try {
      await forgetGatewayBox(id);
      toast.done(t("manage.enrolled.forgot", { id }), t("manage.enrolled.forgotDetail"));
      onChange();
    } catch (error) {
      toast.error(t("manage.enrolled.failed", { id }), message(error), { help: "index" });
    } finally {
      setBusy(null);
    }
  };
  return (
    <PaneSection data-testid="enrolled">
      <GroupTitle>{t("manage.enrolled.title")}</GroupTitle>
      <Group>
        {ids.map((id, index) => (
          <Row key={id} last={index === ids.length - 1}>
            <RowText title={id} />
            <Button size="sm" variant="ghost" disabled={busy !== null} onClick={() => void forget(id)}>
              {busy === id && <Spinner size={14} label={t("manage.enrolled.forget")} />}
              {t("manage.enrolled.forget")}
            </Button>
          </Row>
        ))}
      </Group>
      <GroupCaption>{t("manage.enrolled.caption")}</GroupCaption>
    </PaneSection>
  );
}
