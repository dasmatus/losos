import * as React from "react";
import { Button } from "@/components/ui/button";
import type { BoxAccount, GatewayPeople } from "@/graph/manage/people-types";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection, Row, RowText } from "@/screens/settings/rows";
import { AskDialog } from "./ask-dialog";
import type { GatewayPeopleData } from "./use-gateway-people";

/** The accounts made on one box, which the gateway does not keep. */
export function ElsewhereSection({ answer, people }: { answer: GatewayPeople; people: GatewayPeopleData }) {
  const t = useT();
  const [asked, setAsked] = React.useState<BoxAccount | null>(null);
  const accounts = answer.elsewhere;
  if (accounts.length === 0) return null;
  return (
    <PaneSection data-testid="people-elsewhere" title={t("gatewayPeople.elsewhere")} hint={t("gatewayPeople.elsewhereHint")}>
      <Group>
        {accounts.map((account, index) => (
          <Row key={`${account.box} ${account.name}`} last={index === accounts.length - 1} data-account={account.name}>
            <RowText
              title={account.displayName}
              detail={t(account.owner ? "gatewayPeople.ownerOf" : "gatewayPeople.onBox", {
                name: account.name,
                box: account.box,
              })}
            />
            <Button size="sm" variant="secondary" disabled={people.busy} onClick={() => setAsked(account)}>
              {t("gatewayPeople.adopt")}
            </Button>
          </Row>
        ))}
      </Group>
      <AskDialog
        name={asked?.name ?? null}
        title="gatewayPeople.adoptTitle"
        body="gatewayPeople.adoptBody"
        confirm="gatewayPeople.adopt"
        onClose={() => setAsked(null)}
        onConfirm={(name) => asked !== null && void people.adopt(name, asked.box)}
      />
    </PaneSection>
  );
}
