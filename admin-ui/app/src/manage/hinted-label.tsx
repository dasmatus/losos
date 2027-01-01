import { Hint } from "@/components/hint";
import { Label } from "@/components/ui/label";

/** A field's label whose tooltip says what holds when the field is empty. */
export function HintedLabel({ htmlFor, hint, children }: { htmlFor: string; hint: string; children: string }) {
  return (
    <Hint text={hint}>
      <Label htmlFor={htmlFor} className="mb-1.5 block w-fit">{children}</Label>
    </Hint>
  );
}
