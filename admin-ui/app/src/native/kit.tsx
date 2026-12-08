/* The handful of controls the app's screens use, in two sets: Opaline on
 * Apple platforms (only Opaline there, by design), the admin SPA's ui/
 * components everywhere else. A screen imports from here and never from
 * either set directly, so the rule holds by construction. */

import * as React from "react";

import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { GlassButton } from "@/components/ui/opaline/glass-button";
import { GlassCard, GlassCardContent, GlassCardHeader, GlassCardTitle } from "@/components/ui/opaline/glass-card";
import { GlassInput } from "@/components/ui/opaline/glass-input";
import { GlassSlider } from "@/components/ui/opaline/glass-slider";
import { GlassToolbar, GlassToolbarButton } from "@/components/ui/opaline/glass-toolbar";
import { cn } from "@/lib/utils";
import { useApple } from "./platform";

export function Panel({ title, children }: { title?: string; children: React.ReactNode }) {
  if (useApple()) {
    return (
      <GlassCard className="w-full">
        {title !== undefined && (
          <GlassCardHeader>
            <GlassCardTitle>{title}</GlassCardTitle>
          </GlassCardHeader>
        )}
        <GlassCardContent className="flex flex-col gap-3">{children}</GlassCardContent>
      </GlassCard>
    );
  }
  return (
    <Card className="w-full">
      {title !== undefined && (
        <CardHeader>
          <CardTitle>{title}</CardTitle>
        </CardHeader>
      )}
      <CardContent className="flex flex-col gap-3">{children}</CardContent>
    </Card>
  );
}

export function Action({
  primary = false,
  ...props
}: React.ComponentProps<"button"> & { primary?: boolean }) {
  if (useApple()) {
    return (
      <GlassButton
        variant={primary ? "prominent" : "default"}
        tint={primary ? "rgb(var(--accent-rgb) / 0.88)" : undefined}
        {...props}
      />
    );
  }
  return <Button variant={primary ? "primary" : "secondary"} {...props} />;
}

export function Field(props: React.ComponentProps<"input">) {
  if (useApple()) return <GlassInput {...props} />;
  return <Input {...props} />;
}

export function Level({
  value,
  onValueChange,
  label,
}: {
  value: number;
  onValueChange: (value: number) => void;
  label: string;
}) {
  if (useApple()) return <GlassSlider value={value} onValueChange={onValueChange} aria-label={label} />;
  return (
    <input
      type="range"
      min={0}
      max={100}
      value={value}
      aria-label={label}
      className="w-full accent-accent"
      onChange={(e) => onValueChange(Number(e.currentTarget.value))}
    />
  );
}

export interface Tab<K extends string> {
  key: K;
  label: string;
}

/** The screen switcher: Opaline's glass toolbar on Apple, plain tabs elsewhere. */
export function Tabs<K extends string>({
  tabs,
  active,
  onSelect,
}: {
  tabs: readonly Tab<K>[];
  active: K;
  onSelect: (key: K) => void;
}) {
  if (useApple()) {
    return (
      <GlassToolbar className="mx-auto">
        {tabs.map((tab) => (
          <GlassToolbarButton
            key={tab.key}
            active={tab.key === active}
            className="w-auto px-4 text-[13px]"
            onClick={() => onSelect(tab.key)}
          >
            {tab.label}
          </GlassToolbarButton>
        ))}
      </GlassToolbar>
    );
  }
  return (
    <div role="tablist" className="flex gap-1 border-b border-line">
      {tabs.map((tab) => (
        <button
          key={tab.key}
          type="button"
          role="tab"
          aria-selected={tab.key === active}
          className={cn(
            "px-3 py-2 text-sm text-muted",
            tab.key === active && "border-b-2 border-accent text-ink",
          )}
          onClick={() => onSelect(tab.key)}
        >
          {tab.label}
        </button>
      ))}
    </div>
  );
}

export function Note({ children, tone = "muted" }: { children: React.ReactNode; tone?: "muted" | "bad" }) {
  return <p className={cn("text-sm", tone === "bad" ? "text-crit" : "text-muted")}>{children}</p>;
}
