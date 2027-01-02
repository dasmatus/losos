/* Keeps the cache proxy's totals once a day and shows each day. */
import { parseTriggerDelivery } from "@neon/functions/triggers";
import { History } from "./day-history";
import { Sql } from "./sql";

const history = new History(new Sql(process.env["DATABASE_URL"]), parseTriggerDelivery);

export default (request: Request): Promise<Response> => history.answer(request);
