import { Hint } from "@/components/hint";

/* A person in the list of contacts: their name, and their address or
 * number in its tooltip, which presentation mode paints over too. */

export function PersonName({ name, detail }: { name: string; detail: string }) {
  const shown = <span className="block truncate text-sm font-medium">{name}</span>;
  if (detail === "") return shown;
  return (
    <Hint text={<span data-private="">{detail}</span>} focusable={false}>
      {shown}
    </Hint>
  );
}
