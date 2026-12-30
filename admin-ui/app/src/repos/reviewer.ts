import type { ReviewState } from "./api";

/** Someone who reviews a pull request, or was asked to. */
export interface Reviewer {
  login: string;
  /** `requested` while they have been asked and not answered since. */
  state: ReviewState | "requested";
  requested: boolean;
  is_bot?: boolean;
  commit_id?: string | null;
  previous?: ReviewState | null;
  /** `CODEOWNERS` names them for a file the pull request changes. */
  code_owner?: boolean;
}
