/* Made by scripts/graph.ts from edge/graph/graphql-manage/people.graphql: change that. */

export interface GatewayPeople {
  people: GatewayPerson[];
  /** Accounts that only one box has. */
  elsewhere: BoxAccount[];
  roles: GatewayRole[];
  rules: GatewayRules;
  /** The parts of the boxes a person can be given. */
  sections: string[];
  boxes: PeopleBox[];
}

export interface GatewayPerson {
  name: string;
  /** The name a new account starts with. A person changes theirs on each box. */
  displayName: string;
  groups: string[];
  suspended: boolean;
  /** Whether they have a second factor on one of the boxes. */
  twoFactor: boolean;
  /** The boxes they claimed. Their account there stays as it is. */
  owns: string[];
}

export interface BoxAccount {
  box: string;
  name: string;
  displayName: string;
  /** Whether they claimed that box. */
  owner: boolean;
}

export interface GatewayRole {
  id: string;
  name: string;
  sections: string[];
}

export interface GatewayRules {
  twoFactor: boolean | null;
  /** Days a password lasts; 0 for ever. */
  passwordDays: number | null;
  /** The rules for new passwords, in their language. */
  passwords: string | null;
}

export interface PeopleBox {
  id: string;
  /** inStep, waiting, failed or offline. */
  state: string;
  /** Why it failed, in the box's own words. */
  message: string | null;
}

export interface PersonAddInput {
  name: string;
  displayName?: string | null;
  password: string;
  groups?: string[] | null;
}

export interface PersonChangeInput {
  groups?: string[] | null;
  password?: string | null;
  suspended?: boolean | null;
  /** They set up their authenticator app and passkeys again on every box. */
  forgetFactors?: boolean | null;
}

export interface PersonAdoptInput {
  /** The box whose account it is. */
  box: string;
}

export interface RoleSaveInput {
  /** The role to change; none for a new one. */
  id?: string | null;
  name: string;
  sections?: string[] | null;
}

export interface SignInRulesInput {
  twoFactor: boolean;
  passwordDays: number;
}

export interface PasswordRulesInput {
  /** Empty for no rules. */
  script: string;
  example?: string | null;
}
