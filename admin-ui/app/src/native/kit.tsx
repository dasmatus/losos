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
import { Switch } from "@/components/ui/switch";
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
        tint={primary ? "color-mix(in srgb, var(--accent) 88%, transparent)" : undefined}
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

/** On or off. Opaline has no switch, so Apple gets the web view's checkbox. */
export function Choice({
  checked,
  onChange,
  label,
  disabled = false,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  if (!useApple()) return <Switch isSelected={checked} onChange={onChange} isDisabled={disabled} aria-label={label} />;
  return (
    <input
      type="checkbox"
      className="size-5 accent-accent"
      checked={checked}
      disabled={disabled}
      aria-label={label}
      onChange={(e) => onChange(e.currentTarget.checked)}
    />
  );
}

export function Note({ children, tone = "muted" }: { children: React.ReactNode; tone?: "muted" | "bad" }) {
  return <p className={cn("text-sm", tone === "bad" ? "text-crit" : "text-muted")}>{children}</p>;
}
