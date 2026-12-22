/* What the call's screen and the card that rings are both drawn from: a
 * person's initials, and the round icon button of every control. */

import * as React from "react";
import { Button, type ButtonProps } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";

export function Initials({ name }: { name: string }) {
  const letters = name
    .replace(/^@/, "")
    .split(/[\s:._-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase())
    .join("");
  return <div className="grid size-20 place-items-center rounded-full bg-accent-wash text-2xl font-medium text-accent">{letters || "?"}</div>;
}

export function CallControl({
  label,
  pressed,
  icon,
  onClick,
  variant = "secondary",
}: {
  label: string;
  pressed?: boolean;
  icon: React.ComponentProps<typeof KeylineIcon>["icon"];
  onClick(): void;
  variant?: ButtonProps["variant"];
}) {
  return (
    <Button
      variant={variant}
      size="lg"
      className="size-12 rounded-full p-0"
      {...(pressed !== undefined ? { "aria-pressed": pressed } : {})}
      aria-label={label}
      title={label}
      onClick={onClick}
    >
      <KeylineIcon icon={icon} size={20} />
    </Button>
  );
}
