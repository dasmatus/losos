import { AgentsSection } from "./agents-section";
import { PicturesSection } from "./pictures-section";

/* The Account pane's sections on what others may see and do for the
 * person: pictures from other people, and their own AI tools. */
export function PrivacySections({ disabled }: { disabled: boolean }) {
  return (
    <>
      <PicturesSection disabled={disabled} />
      <AgentsSection disabled={disabled} />
    </>
  );
}
