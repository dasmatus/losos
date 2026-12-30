import * as React from "react";
import { PersonAvatar, RoleBadge } from "@/components/person";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { GatewayPeople, GatewayPerson } from "@/graph/manage/people-types";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { AccessDialog, PasswordDialog, roleOf, useSectionName, accessOf } from "@/screens/settings/pane-users";
import { Group, GroupCaption, PaneSection, Row, RowText, StackRow } from "@/screens/settings/rows";
import { AskDialog } from "./ask-dialog";
import type { GatewayPeopleData } from "./use-gateway-people";

type Ask = "access" | "password" | "factors" | "suspend" | "remove";

interface PeopleListProps {
  answer: GatewayPeople;
  people: GatewayPeopleData;
}

/** Everyone the gateway keeps on its boxes. */
export function PeopleList({ answer, people }: PeopleListProps) {
  const t = useT();
  const [asked, setAsked] = React.useState<{ about: GatewayPerson; ask: Ask } | null>(null);
  const close = () => setAsked(null);
  const about = (ask: Ask) => (asked?.ask === ask ? asked.about : null);
  return (
    <PaneSection data-testid="gateway-people" title={t("gatewayPeople.list")}>
      <Group>
        {answer.people.length === 0 && (
          <Row last>
            <RowText title={t("gatewayPeople.none")} hint={t("gatewayPeople.noneHint")} />
          </Row>
        )}
        {answer.people.map((person) => (
          <PersonRow
            key={person.name}
            person={person}
            roles={answer.roles}
            disabled={people.busy}
            onAsk={(ask) =>
              ask === "suspend" && person.suspended
                ? void people.suspend(person.name, false)
                : setAsked({ about: person, ask })
            }
          />
        ))}
      </Group>
      <GroupCaption>{t("gatewayPeople.caption")}</GroupCaption>
      <AccessDialog
        person={about("access")}
        sections={answer.sections}
        roles={answer.roles}
        people={people}
        onClose={close}
      />
      <PasswordDialog person={about("password")} people={people} onClose={close} />
      <AskDialog
        name={about("factors")?.name ?? null}
        title="users.resetDialog.title"
        body="users.resetDialog.body"
        confirm="users.resetDialog.confirm"
        onClose={close}
        onConfirm={(name) => void people.resetFactors(name)}
      />
      <AskDialog
        name={about("suspend")?.name ?? null}
        title="gatewayPeople.suspendTitle"
        body="gatewayPeople.suspendBody"
        confirm="gatewayPeople.suspend"
        onClose={close}
        onConfirm={(name) => void people.suspend(name, true)}
      />
      <AskDialog
        name={about("remove")?.name ?? null}
        title="users.removeDialog.title"
        body="gatewayPeople.removeBody"
        confirm="users.action.remove"
        onClose={close}
        onConfirm={(name) => void people.remove(name)}
      />
    </PaneSection>
  );
}

interface PersonRowProps {
  person: GatewayPerson;
  roles: GatewayPeople["roles"];
  disabled: boolean;
  onAsk: (ask: Ask) => void;
}

function PersonRow({ person, roles, disabled, onAsk }: PersonRowProps) {
  const t = useT();
  const sectionName = useSectionName();
  const access = accessOf(person.groups);
  const role = roleOf(person.groups);
  const custom = roles.find((one) => access.role === `custom:${one.id}`);
  const parts = (custom?.sections ?? access.parts).map(sectionName).join(", ");
  const actions: [Ask, MessageKey][] = [
    ...(person.twoFactor ? [["factors", "users.action.resetFactors"] as [Ask, MessageKey]] : []),
    ["access", "users.action.access"],
    ["password", "users.action.password"],
    ["suspend", person.suspended ? "gatewayPeople.resume" : "gatewayPeople.suspend"],
    ["remove", "users.action.remove"],
  ];
  return (
    <StackRow data-person={person.name} className="gap-1.5">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-2">
        <PersonAvatar person={{ ...person, role }} size="md" showRole />
        <div className="min-w-0 flex-1">
          <p className="truncate text-sm leading-snug text-ink">{person.displayName}</p>
          <p className="truncate text-[12.5px] leading-snug text-ink">{person.name}</p>
        </div>
        <div className="flex shrink-0 flex-wrap items-center gap-1.5">
          {person.suspended && <Badge variant="crit">{t("moderation.suspended")}</Badge>}
          {person.twoFactor && <Badge variant="ok">{t("users.badge.twoFactor")}</Badge>}
          <RoleBadge person={{ role, roleName: custom?.name ?? null }} />
        </div>
      </div>
      {role !== "admin" && role !== "guest" && (
        <p className="text-[12.5px] leading-snug text-ink">
          {parts !== ""
            ? t("users.canChange", { list: parts })
            : t(access.viewer ? "users.seesEverything" : "users.canChangeNothing")}
        </p>
      )}
      {person.owns.length > 0 && (
        <p className="text-[12.5px] leading-snug text-ink">
          {t("gatewayPeople.owns", { list: person.owns.join(", ") })}
        </p>
      )}
      <div className="flex flex-wrap justify-end gap-2 pt-0.5">
        {actions.map(([ask, label]) => (
          <Button key={ask} size="sm" variant="secondary" disabled={disabled} onClick={() => onAsk(ask)}>
            {t(label)}
          </Button>
        ))}
      </div>
    </StackRow>
  );
}
