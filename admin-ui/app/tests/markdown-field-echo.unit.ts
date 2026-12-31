/* Unit checks: which values a Markdown field takes for its own text coming
 * back late, and which replace what is typed. */

import assert from "./assert.ts";
import { Echoes } from "../src/components/markdown-field-echo.ts";

const echoes = new Echoes();
for (const text of ["h", "he", "hel"]) echoes.sent(text);
assert.equal(echoes.returned("he"), true, "a text the field reported earlier is its own");
assert.equal(echoes.returned("h"), false, "an older one has been dealt with, so it is a new value");
assert.equal(echoes.returned("hel"), false, "a new value leaves nothing to wait for");

echoes.sent("hello");
assert.equal(echoes.returned(""), false, "clearing the field after sending is a new value");
assert.equal(echoes.returned(""), false, "and stays one");
console.log("markdown-field-echo: ok");
