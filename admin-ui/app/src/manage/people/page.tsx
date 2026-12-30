import { Alert, AlertDescription } from "@/components/ui/alert";
import type { GatewayPeople } from "@/graph/manage/people-types";
import { useT } from "@/lib/i18n-react";
import { PageRules, useDraftRules } from "@/lib/password-rules/use-password-rules";
import { CustomRolesSection, NewPersonSection, RoleTableSection } from "@/screens/settings/pane-users";
import { PasswordRulesSection } from "@/screens/settings/password-rules-section";
import { PaneHeader } from "@/screens/settings/rows";
import { SignInRulesSection } from "@/screens/settings/sign-in-rules-section";
import { ElsewhereSection } from "./elsewhere";
import { PeopleList } from "./list";
import { useGatewayPeople, type GatewayPeopleData } from "./use-gateway-people";

/** People: who may sign in to the boxes of this gateway, and how. */
export function PeoplePage() {
  const t = useT();
  const people = useGatewayPeople();
  const { answer, failed } = people;
  return (
    <>
      <PaneHeader title={t("gatewayPeople.title")} summary={t("gatewayPeople.summary")} />
      {failed !== null && (
        <Alert variant="crit" className="mb-4">
          <AlertDescription>{t("manage.key.failed", { message: failed })}</AlertDescription>
        </Alert>
      )}
      {answer !== null && <Sections answer={answer} people={people} />}
    </>
  );
}

function Sections({ answer, people }: { answer: GatewayPeople; people: GatewayPeopleData }) {
  const t = useT();
  const { rules } = answer;
  const undecided = rules.twoFactor === null || rules.passwordDays === null;
  // The fields below judge a new password by the gateway's rules.
  const passwords = useDraftRules(rules.passwords ?? "");
  return (
    <PageRules.Provider value={passwords}>
      <Behind answer={answer} />
      <PeopleList answer={answer} people={people} />
      <ElsewhereSection answer={answer} people={people} />
      <NewPersonSection view={answer} people={people} locked={false} caption={t("gatewayPeople.formCaption")} />
      <CustomRolesSection view={answer} people={people} disabled={people.busy} />
      <RoleTableSection />
      <SignInRulesSection
        rules={{ twoFactor: rules.twoFactor ?? false, passwordDays: rules.passwordDays ?? 0 }}
        people={people}
        disabled={people.busy}
        undecided={undecided ? t("gatewayPeople.undecided") : null}
      />
      <PasswordRulesSection disabled={people.busy} send={people.setPasswordRules} />
    </PageRules.Provider>
  );
}

/** The boxes that do not have these people yet, and why. */
function Behind({ answer }: { answer: GatewayPeople }) {
  const t = useT();
  const late = answer.boxes.filter((box) => box.state !== "inStep");
  if (late.length === 0) return null;
  return (
    <Alert className="mb-4" data-testid="people-behind">
      <AlertDescription>
        {late.map((box) => (
          <p key={box.id}>
            {box.state === "failed"
              ? t("gatewayPeople.box.failed", { name: box.id, message: box.message ?? "" })
              : t(box.state === "offline" ? "gatewayPeople.box.offline" : "gatewayPeople.box.waiting", { name: box.id })}
          </p>
        ))}
      </AlertDescription>
    </Alert>
  );
}
