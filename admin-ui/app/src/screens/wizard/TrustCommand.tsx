/* The quick way through step 1: one line, pasted into a terminal.
 *
 * The box renders two installers from its certificate (modules/setup.nix,
 * from modules/setup/trust.{ts,ps1}) and serves them next to it. This builds
 * the line that fetches the right one for the computer the owner is at and
 * pipes it into its runtime: node for the TypeScript one, iex for PowerShell.
 * What the line does, and the script to read first, are in TrustDetails.tsx.
 *
 * Always `http://`, whatever this page is on. The box answers on :80 whether
 * or not :443 is trusted, and the certificate that would let curl verify the
 * https address is what the script is about to install.
 */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { Copy } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { CodeBlock, CodeBlockContent } from "@/components/ui/code-block";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import type { SetupInstallers } from "./api";
import { copyText } from "./copy";

export type Platform = "unix" | "windows" | "phone";

/** Where this page is being read. A phone has no terminal, so it gets the
 *  certificate; everything else is one of the two scripts. The user agent is
 *  a hint for the default only: the owner can switch. */
export function detectPlatform(): Platform {
  const ua = navigator.userAgent;
  if (/iPhone|iPad|iPod|Android/i.test(ua)) return "phone";
  if (/Windows/i.test(ua)) return "windows";
  return "unix";
}

/* The box, on plain http, at an address a terminal can reach.
 *
 * The box's own IP address (state.json `address`, the one this request
 * arrived on) comes first: it works from this computer and from the next
 * one the owner reads the line to, where the page's `mattbox.local` may
 * not resolve. The page's own host wins only when it carries an explicit
 * port: that is a port forward (a VM's `localhost:8080`), where the address
 * the box sees on its side is not reachable from this one. An https port
 * would be the wrong one for :80, so only an http port rides along. */
export function boxBase(address: string | null): string {
  const { protocol, host, hostname, port } = window.location;
  if (protocol === "http:" && port !== "") return `http://${host}`;
  return `http://${address ?? hostname}`;
}

export function scriptFor(platform: Platform, install: SetupInstallers, address: string | null): string {
  return boxBase(address) + (platform === "windows" ? install.ps1 : install.node);
}

export function commandFor(platform: Platform, install: SetupInstallers, address: string | null): string {
  const script = scriptFor(platform, install, address);
  return platform === "windows" ? `irm ${script} | iex` : `curl -fsSL ${script} | node`;
}

export function TrustCommand({ command }: { command: string }) {
  const t = useT();
  const lineRef = React.useRef<HTMLPreElement>(null);

  // The outcome is a toast, not a label swap on the button: the button keeps
  // saying what it does, and the stack says what just happened.
  const copy = async () => {
    if (await copyText(command, lineRef.current)) {
      toast.success(t("wizard.trust.quick.copiedTitle"), t("wizard.trust.quick.copiedBody"));
    } else {
      toast.error(t("wizard.copyFailedTitle"), t("wizard.trust.quick.copyFailed"), { help: "certificate-warning" });
    }
  };

  return (
    <div className="wizard-line flex items-center gap-2" data-testid="trust-command">
      <CodeBlock size="sm" className="min-w-0 flex-1">
        <CodeBlockContent ref={lineRef} data-testid="trust-command-line" wrap>
          {command}
        </CodeBlockContent>
      </CodeBlock>
      <Button variant="outline" size="lg" onClick={copy}>
        <KeylineIcon icon={Copy} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("wizard.trust.quick.copy")}
      </Button>
    </div>
  );
}
