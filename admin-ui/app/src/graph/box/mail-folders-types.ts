/* Made by scripts/graph.ts from backend/graphql/mail-folders.graphql: change that. */

export interface MailFolderCreate {
  id: string;
}

export interface MailFolderCreateInput {
  name: string;
  parentId?: string | null;
}

export interface MailFolderUpdate {
  ok: boolean;
}

export interface MailFolderUpdateInput {
  name?: string | null;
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
  field: string;
  value: string;
}
