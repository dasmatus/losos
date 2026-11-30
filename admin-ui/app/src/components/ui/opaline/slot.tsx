/* Vendored from Opaline (https://opaline.buildlab.in/, registry
 * `liquid-glass`), which vendors radix-ui's `Slot`. Kept local so the app
 * does not add a `radix-ui` dependency; behavior is the subset Opaline
 * uses: merge props onto the single child, chain event handlers, join
 * className, merge refs, and honor a `Slottable` marker child so sibling
 * chrome (the glass layers) is kept inside the slotted element. */

import * as React from "react";

export type SlotProps = {
  children?: React.ReactNode;
  ref?: React.Ref<unknown>;
} & Record<string, unknown>;

function isHandler(key: string): boolean {
  return /^on[A-Z]/.test(key) && key.length > 2;
}

function mergeRefs(...refs: Array<React.Ref<unknown> | undefined>): React.RefCallback<unknown> {
  return (node) => {
    for (const ref of refs) {
      if (!ref) continue;
      if (typeof ref === "function") ref(node);
      else (ref as React.MutableRefObject<unknown>).current = node;
    }
  };
}

function mergeSlotProps(slotProps: Record<string, unknown>, childProps: Record<string, unknown>): Record<string, unknown> {
  const slot = { ...slotProps };
  delete slot.children;
  const merged: Record<string, unknown> = { ...slot, ...childProps };
  delete merged.children;
  for (const key of Object.keys(slot)) {
    const slotValue = slot[key];
    const childValue = childProps[key];
    if (key === "className") {
      merged.className = [slotValue, childValue].filter(Boolean).join(" ");
      continue;
    }
    if (key === "style") {
      merged.style = { ...(slotValue as object), ...(childValue as object) };
      continue;
    }
    if (isHandler(key) && typeof slotValue === "function") {
      const childHandler = typeof childValue === "function" ? (childValue as (...a: unknown[]) => void) : undefined;
      merged[key] = (...args: unknown[]) => {
        (slotValue as (...a: unknown[]) => void)(...args);
        childHandler?.(...args);
      };
    }
  }
  return merged;
}

/** Marks which child of `Slot` receives the slotted props; siblings render as-is. */
export function Slottable({ children }: { children?: React.ReactNode }) {
  return <>{children}</>;
}

export function Slot({ children, ref, ...slotProps }: SlotProps) {
  const childArray = React.Children.toArray(children);
  let slottableChild: React.ReactElement | null = null;
  const siblings: React.ReactNode[] = [];
  for (const child of childArray) {
    if (React.isValidElement(child) && child.type === Slottable) {
      const inner = React.Children.toArray((child.props as { children?: React.ReactNode }).children);
      for (const innerChild of inner) {
        if (React.isValidElement(innerChild)) slottableChild = innerChild;
        else siblings.push(innerChild);
      }
      continue;
    }
    siblings.push(child);
  }
  // Not wrapped in `Slottable`: the first element child receives the props.
  const target = slottableChild ?? childArray.find((child): child is React.ReactElement => React.isValidElement(child)) ?? null;
  if (!target) return <>{children}</>;
  const targetProps = (target.props ?? {}) as Record<string, unknown>;
  const targetRef = (targetProps.ref ?? (target as { ref?: React.Ref<unknown> }).ref) as React.Ref<unknown> | undefined;
  const targetChildren = React.Children.toArray((targetProps.children ?? null) as React.ReactNode);
  const targetSiblings = slottableChild ? siblings.filter((s) => !React.isValidElement(s) || s.type !== Slottable) : [];
  // Sibling chrome around a slotted element is injected inside it; without
  // `Slottable`, the child's own children are left alone.
  const rendered = React.cloneElement(
    target as React.ReactElement<any>,
    { ...mergeSlotProps(slotProps, targetProps), ref: mergeRefs(ref, targetRef) },
    ...(slottableChild ? [...targetSiblings, ...targetChildren] : targetChildren),
  );
  return <>{rendered}</>;
}
