import { MachinesPane } from "./pane-machines";
import { T3CodeSection } from "./t3code-section";
import type { SettingsForm } from "./use-settings-form";

/* The Machines page: this box's own T3 Code machines, whose number is a
 * line of the draft, over the mesh's market of machines, where every action
 * is its own request and touches no draft. */

export function MachinesPage({ form }: { form: SettingsForm }) {
  return (
    <>
      <T3CodeSection form={form} />
      <MachinesPane locked={form.locked} />
    </>
  );
}
