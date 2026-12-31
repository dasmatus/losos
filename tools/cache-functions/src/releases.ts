/* Shows what the releases on the cache proxy's list install. */
import { Releases } from "./release-api";
import { ReleaseTable } from "./release-table";
import { Sql } from "./sql";

const releases = new Releases(new ReleaseTable(new Sql(process.env["DATABASE_URL"])));

export default (request: Request): Promise<Response> => releases.answer(request);
