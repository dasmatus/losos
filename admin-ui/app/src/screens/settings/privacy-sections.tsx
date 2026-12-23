import { AgentsSection } from "./agents-section";
import { PicturesSection } from "./pictures-section";
import { ThisComputerSection } from "./this-computer-section";

/* The Account pane's sections on what others may see and do for the
 * person: pictures from other people, and their own AI tools; in the
 * LosOS app, setting up this computer too. */
export function PrivacySections({ disabled }: { disabled: boolean }) {
  return (
    <>
      <PicturesSection disabled={disabled} />
      <AgentsSection disabled={disabled} />
      <ThisComputerSection />
    </>
  );
}
