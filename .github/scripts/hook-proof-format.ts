// Markdown for the hook-proof check: the results table, warnings, and the
// proof itself in a collapsed block, so the record survives after the ref
// is deleted.

import { appendFileSync } from "node:fs";
import type { ProofCheck } from "./hook-proof";

function cell(text: string): string {
  return text.replace(/\\/g, "\\\\").replace(/\|/g, "\\|").replace(/\r?\n/g, " ");
}

export function renderTable(checks: ProofCheck[]): string {
  const rows = checks.map(
    (check) => `| ${cell(check.name)} | ${check.ok ? "pass" : "fail"} | ${cell(check.detail)} |`,
  );
  return ["| check | result | detail |", "| --- | --- | --- |", ...rows].join("\n");
}

export function renderDetails(proofText: string | null): string {
  if (proofText === null) return "";
  return ["<details>", "<summary>proof.json</summary>", "", "```json", proofText.trimEnd(), "```", "", "</details>"].join(
    "\n",
  );
}

export function renderSummary(checks: ProofCheck[], warnings: string[], proofText: string | null): string {
  const lines = ["## hook proof", "", renderTable(checks)];
  if (warnings.length > 0) lines.push("", ...warnings.map((warning) => `- ${warning}`));
  const details = renderDetails(proofText);
  if (details !== "") lines.push("", details);
  return `${lines.join("\n")}\n`;
}

export function emitSummary(text: string): void {
  console.log(text);
  const summary = process.env.GITHUB_STEP_SUMMARY;
  if (summary) appendFileSync(summary, text);
}
