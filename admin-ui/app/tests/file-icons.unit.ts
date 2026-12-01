import assert from "./assert.ts";
import { fileTypeIcon, fileTypeKind } from "../src/lib/file-icons.ts";

assert.equal(fileTypeKind("plan.pdf"), "pdf");
assert.equal(fileTypeKind("notes.md"), "text");
assert.equal(fileTypeKind("budget.ods"), "spreadsheet");
assert.equal(fileTypeKind("Documents", true), "folder");
assert.equal(fileTypeKind("mystery"), "file");
assert.ok(fileTypeIcon("plan.pdf") !== fileTypeIcon("notes.md"), "pdf and note glyphs differ");
assert.ok(fileTypeIcon("plan.pdf") !== fileTypeIcon("Documents", true), "pdf and folder glyphs differ");
console.log("ok");
