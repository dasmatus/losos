import * as React from "react";
import { Hint, type HintControl, HintMark } from "@/components/hint";

/* A title and its description, kept apart in the tree, joined as one hint.
 * Field, Item and Empty each draw a title (FieldLabel, ItemTitle,
 * EmptyTitle) and a description (FieldDescription, ItemDescription,
 * EmptyDescription) as siblings. The description is visually hidden and
 * hands its words up to the scope; the title becomes the hint's trigger.
 * The words sit in a ref, so a description that changes does not re-render
 * the scope: `present` only flips when one mounts or unmounts. */

interface HintShared {
  words: React.RefObject<React.ReactNode>;
  present: boolean;
  setPresent: (present: boolean) => void;
  control: React.RefObject<HintControl | null>;
}

const HintScopeContext = React.createContext<HintShared | null>(null);

/** Provides a scope and hands back its control, so the owner can open the
 *  hint under a control that takes keyboard focus. */
export function useHintScope() {
  const words = React.useRef<React.ReactNode>(null);
  const control = React.useRef<HintControl | null>(null);
  const [present, setPresent] = React.useState(false);
  const shared = React.useMemo(() => ({ words, present, setPresent, control }), [present]);
  const Provider = HintScopeContext.Provider;
  return { shared, Provider, control, present };
}

function ScopeWords() {
  const shared = React.useContext(HintScopeContext);
  return <>{shared?.words.current}</>;
}

/** Wraps a scope's title in the hint, when the scope has a description. */
export function HintScopeTitle({ children }: { children: React.ReactElement }) {
  const shared = React.useContext(HintScopeContext);
  if (shared === null || !shared.present) return children;
  return (
    <Hint text={<ScopeWords />} focusable={false} silent forward control={shared.control}>
      {children as React.ReactElement<{ className?: string }>}
    </Hint>
  );
}

/** The description's hidden copy. Outside a scope there is no title to
 *  carry it, so it hangs on a HintMark beside where it was. */
export function HintScopeWords({
  slot,
  className,
  children,
  ...props
}: React.ComponentPropsWithoutRef<"p"> & { slot: string }) {
  const shared = React.useContext(HintScopeContext);
  if (shared !== null) shared.words.current = children;
  const setPresent = shared?.setPresent;
  React.useEffect(() => {
    setPresent?.(true);
    return () => setPresent?.(false);
  }, [setPresent]);
  return (
    <>
      <p data-slot={slot} className={["sr-only", className].filter(Boolean).join(" ")} {...props}>
        {children}
      </p>
      {shared === null && <HintMark text={children} />}
    </>
  );
}
