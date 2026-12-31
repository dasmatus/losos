import { AgentsSection } from "./agents-section";
import { AppSyncSection } from "./app-sync";
import { PicturesSection } from "./pictures-section";
import { ThisComputerSection } from "./this-computer-section";

/* The Account pane's sections on what others may see and do for the
 * person: pictures from other people, and their own AI tools; in the
 * LosOS app, its files on this device and setting up this computer too. */
export function PrivacySections({ disabled }: { disabled: boolean }) {
  return (
    <>
      <PicturesSection disabled={disabled} />
      <AgentsSection disabled={disabled} />
      <AppSyncSection />
      <ThisComputerSection />
    </>
  );
}
