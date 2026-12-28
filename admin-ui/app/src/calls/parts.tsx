/* What the call's screen and the card that rings are both drawn from: a
 * person's initials, and the round icon button of every control. */

import * as React from "react";
import { Button, type ButtonProps } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";

export function Initials({ name, size = "lg" }: { name: string; size?: "md" | "lg" }) {
  const letters = name
    .replace(/^@/, "")
    .split(/[\s:._-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase())
    .join("");
  return (
    <div
      className={cn(
        "grid place-items-center rounded-full bg-accent-wash font-medium text-accent",
        size === "md" ? "size-16 text-xl" : "size-20 text-2xl",
      )}
    >
      {letters || "?"}
    </div>
  );
}

export function CallControl({
  label,
  pressed,
  icon,
  onClick,
  variant = "secondary",
  size = "md",
}: {
  label: string;
  pressed?: boolean;
  icon: React.ComponentProps<typeof KeylineIcon>["icon"];
  onClick(): void;
  variant?: ButtonProps["variant"] | "accept";
  size?: "md" | "lg";
}) {
  const active = pressed === true && variant === "secondary";
  const buttonVariant = variant === "accept" ? "primary" : variant;
  const tone =
    variant === "accept"
      ? "bg-ok text-surface hover:opacity-90"
      : active
        ? "border-ink bg-ink text-surface hover:bg-ink hover:opacity-90"
        : undefined;
  return (
    <Button
      variant={buttonVariant}
      size="lg"
      className={cn("rounded-full p-0", size === "md" ? "size-12" : "size-14", tone)}
      {...(pressed !== undefined ? { "aria-pressed": pressed } : {})}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <KeylineIcon icon={icon} size={size === "md" ? 20 : 22} />
    </Button>
  );
}
