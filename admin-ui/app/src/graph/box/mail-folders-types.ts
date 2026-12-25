/* Made by scripts/graph.ts from backend/graphql/mail-folders.graphql: change that. */

export interface MailFolderCreate {
  id: string;
}

export interface MailFolderCreateInput {
  name: string;
  /** The folder it goes into; the top when left out. */
  parentId?: string | null;
}

export interface MailFolderUpdate {
  ok: boolean;
}

export interface MailFolderUpdateInput {
  /** The old name stays when left out. */
  name?: string | null;
  /** The folder it goes into. Null moves it to the top; left out, it stays where it is. */
  parentId?: string | null;
}

export interface MailFolderRemove {
  moved: number;
}

export interface MailFilters {
  filters: MailFilter[];
}

export interface MailFilter {
  name: string;
  enabled: boolean;
  /** Every condition must hold, or one is enough. */
  match: string;
  conditions: MailFilterCondition[];
  /** The folder it files into, the bin included; null leaves it in the inbox. */
  moveTo: string | null;
  markRead: boolean;
  flag: boolean;
}

export interface MailFilterCondition {
  field: string;
  value: string;
}

export interface MailFiltersSet {
  filters: MailFilter[];
}

export interface MailFiltersSetInput {
  filters: MailFilterInput[];
}

export interface MailFilterInput {
  name: string;
  /** On when left out. */
  enabled?: boolean | null;
  /** all or any: every condition must hold, or one is enough. all when left out. */
  match?: string | null;
  conditions: MailFilterConditionInput[];
  /** The folder it files into, the bin included; null leaves it in the inbox. */
  moveTo?: string | null;
  markRead?: boolean | null;
  flag?: boolean | null;
}

export interface MailFilterConditionInput {
  /** from, to (To and Cc) or subject. */
  field: string;
  /** Text the field contains, letter case aside. */
  value: string;
}
