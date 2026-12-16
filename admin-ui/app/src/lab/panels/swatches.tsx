/* A row of colour swatches: none, the six JSON Canvas presets (Obsidian's
 * red, orange, yellow, green, cyan and purple) and a colour of one's own. */

import type * as React from "react";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Colors, colorValue, isColor } from "../canvas/colors";

export function colorNames(): MessageKey[] {
  return ["dg.color.red", "dg.color.orange", "dg.color.yellow", "dg.color.green", "dg.color.cyan", "dg.color.purple"];
}

function swatch(c: string | undefined): React.CSSProperties | undefined {
  const v = colorValue(c);
  return v ? ({ "--dg-card": v } as React.CSSProperties) : undefined;
}

/** `value`: the colour all picked things share, "mixed", or "" for none. */
export function Swatches({ value, onChange }: { value: string; onChange: (color: string | null) => void }) {
  const t = useT();
  const names = colorNames();
  const custom = value !== "" && value !== "mixed" && !(Colors.presets as readonly string[]).includes(value);
  return (
    <div role="radiogroup" aria-label={t("dg.props.color")} className="flex flex-wrap items-center gap-1.5" data-testid="swatches">
      <button type="button" role="radio" aria-checked={value === ""} aria-label={t("dg.color.none")} className="dg-swatch none" onClick={() => onChange(null)} />
      {Colors.presets.map((p, i) => (
        <button
          key={p}
          type="button"
          role="radio"
          aria-checked={value === p}
          aria-label={t(names[i]!)}
          className="dg-swatch"
          style={swatch(p)}
          onClick={() => onChange(p)}
        />
      ))}
      <input
        type="color"
        aria-label={t("dg.color.custom")}
        aria-checked={custom}
        className={cn("dg-swatch custom", custom && "picked")}
        value={custom && isColor(value) && value.length === 7 ? value : "#888888"}
        onChange={(e) => onChange(e.target.value)}
      />
    </div>
  );
}
