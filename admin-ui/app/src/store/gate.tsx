/**
 * The connection gate on store add-ons (MCP servers): they install and run
 * only while the box reaches an official edge directly (primary or tertiary
 * path). lososd sends the gate with the MCP list; an older box sends none,
 * which reads as open, the way it behaved before.
 */
import { Alert, AlertDescription } from "@/components/ui/alert";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { Alert as AlertIcon } from "@keyline-icons/react";

/** Whether add-ons may be installed and run now. Browsing is open either way. */
export interface StoreGate {
  open: boolean;
  /** "primary" | "secondary" | "tertiary", when the box has an edge. */
  tier?: string;
  /** "noEdge" | "secondaryPath" | "unknownTier", when closed. */
  reason?: string;
  /** The box's own sentence, when closed. */
  message?: string;
}

/** True only for a gate the box sent and that is shut. */
export function gateClosed(gate: StoreGate | undefined): boolean {
  return gate !== undefined && !gate.open;
}

/** The sentence for a closed gate's reason; an unknown one reads as no edge. */
export function gateReasonKey(reason: string | undefined): MessageKey {
  switch (reason) {
    case "secondaryPath":
      return "storeMcps.gate.secondaryPath";
    case "unknownTier":
      return "storeMcps.gate.unknownTier";
    default:
      return "storeMcps.gate.noEdge";
  }
}

/** Why add-ons are off, above the shelf; nothing while the gate is open. */
export function GateNotice({ gate, className }: { gate: StoreGate | undefined; className?: string }) {
  const t = useT();
  if (!gateClosed(gate)) return null;
  return (
    <Alert variant="warn" className={className} data-testid="store-mcps-gate" data-reason={gate?.reason ?? ""}>
      <KeylineIcon icon={AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertDescription>
        <p className="font-medium">{t("storeMcps.gate.title")}</p>
        <p>{t(gateReasonKey(gate?.reason))}</p>
      </AlertDescription>
    </Alert>
  );
}
