import { Navigate, useParams } from "react-router-dom";
import { ErrorAlert, NotFound } from "./parts";
import { gp } from "./paths";
import { ask } from "./questions";
import { notFound } from "./store";
import { useRead } from "./use-read";

/** `#12` of a repository: the pull request of that number, or the issue
 *  under the name the tracker gave it. */
export function ByNumber() {
  const { owner = "", repo = "", number = "" } = useParams();
  const found = useRead(ask.byNumber(owner, repo, Number(number)));
  if (notFound(found.error)) return <NotFound />;
  if (found.data === null) return <ErrorAlert error={found.error} />;
  if (found.data.pull_request != null) return <Navigate to={gp(`/${owner}/${repo}/pulls/${number}`)} replace />;
  return found.data.key === null ? <NotFound /> : <Navigate to={gp(`/issues/${found.data.key}`)} replace />;
}
