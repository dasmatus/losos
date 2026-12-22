import { SetUpHere } from "@/components/set-up-here";
import { inDesktopApp } from "@/lib/desktop-app";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection, Row, RowText } from "./rows";

/* Account › This computer, in the LosOS app alone: Git, files and AI tools
 * on this computer, set up by the app with `losos`. */
export function ThisComputerSection() {
  const t = useT();
  if (!inDesktopApp()) return null;
  return (
    <PaneSection data-testid="account-this-computer">
      <Group>
        <Row last>
          <RowText title={t("native.here.title")} />
          <SetUpHere />
        </Row>
      </Group>
    </PaneSection>
  );
}
