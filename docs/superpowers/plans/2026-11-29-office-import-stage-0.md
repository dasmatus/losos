# Office Import Stage 0 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace lossy tag-stripping Office import with a two-step prepare/create pipeline that preserves document structure through consolidated HTML and emits parseable native MDX.

**Architecture:** Rust extracts the relevant ZIP parts, mechanically normalizes XML markup into HTML custom elements, and returns one bounded HTML document. The browser parses that document once with `DOMParser`, converts it to MDX, validates with `parseMdx`, and sends the accepted body plus media back for file creation. No Collabora, LibreOffice, WOPI, wasm HTML parser, html5ever, or heavy new Rust crate.

**Tech Stack:** Rust/actix-web (the backend's existing framework), `zip = 9`, TypeScript/React, `DOMParser`, existing losos-mdx validator, Nix checks, Bend proofs.

**Spec:** Parent agent directive for Stage 0 of the LosOS Office import fix (this conversation).

## Global Constraints

- Reject source packages > 8 MiB, consolidated HTML > 8 MiB, individual media > 4 MiB, and final MDX > losos-mdx 1 MiB source limit.
- Every failure is returned as an error; never return `{}` or claim success after a failure.
- Prepare must not create a file; create must validate before writing and use `CreateMode::Unique`.
- Consolidated HTML shape is exactly `<section id="office" data-name data-ext data-target>` with `<template data-losos-part="…">`, `<main data-losos-part="…">`, and `<template data-losos-media="…" data-losos-name data-mime>BASE64</template>` children.
- Normalization is mechanical: replace `prefix:` in element names with `prefix-`, change `r:id`/`r:embed` to `data-r-id`/`data-r-embed`, expand self-closing tags, drop XML declarations/PIs/DOCTYPEs, and leave character entities for `DOMParser`.
- No old flag-toggle tag stripper, hard-coded 3-slide/first-sheet shortcuts, or fake-success UI may remain.
- Changes stay uncommitted; Conventional Commit style applies to any future commit message.

## Review Focus

- Malicious or malformed ZIP entries and path traversal: reject or skip safely, never write outside the source directory. Test with an entry named `../escape`.
- Part selection order and slide order: DOCX merges metadata before body content; PPTX uses `p:sldIdLst` rather than filename order; XLSX uses workbook sheet order. Test with fixtures whose filenames disagree with document order.
- Oversize and invalid MDX: prepare rejects input over caps, create validates MDX before file creation, and failed create leaves no file. Test each cap and an invalid MDX body.
- Entity and attribute normalization: character entities survive to the browser and `r:id`/`r:embed` become usable attributes. Test an entity and a relationship reference in a fixture.
- Missing optional parts: absent styles, notes, headers, or media do not fail an otherwise valid document. Test a minimal fixture lacking optional parts.

---

### Task 1: Backend part selection, normalization, and prepare unit tests

**Files:**
- Modify: `backend/src/office/import.rs`
- Test: `backend/tests/office_import_prepare.rs`

**Interfaces:**
- Consumes: source package bytes and extension from existing backend upload/storage APIs.
- Produces: `prepare_office_import` returning one HTML string plus a structured error; helpers `select_parts`, `normalize_part`, `find_media`.

- [ ] **Step 1: Write failing tests for part selection and normalization**

Assert all relevant DOCX/XLSX/PPTX/ODF parts are selected in the specified order, `w:p` becomes `<w-p>`, `r:id` becomes `data-r-id`, self-closing tags expand, XML declarations/doctypes/PIs are removed, entities remain literal, oversize packages are rejected, and traversal paths are rejected.

- [ ] **Step 2: Run the new test target and verify the expected red failure**

Use the narrowest `cargo test` target with bounded jobs (`CARGO_BUILD_JOBS=2`).

- [ ] **Step 3: Implement extraction and normalization**

Use `zip = 9`; process only whitelisted parts; reject packages > 8 MiB and HTML > 8 MiB; media > 4 MiB is rejected; emit the exact consolidated HTML shape.

- [ ] **Step 4: Run the test target and fix only failures caused by this task**

- [ ] **Step 5: Refactor if needed and rerun the target**

### Task 2: Backend two-step routes and create tests

**Files:**
- Modify: `backend/src/cloud/office.rs`
- Modify: `backend/src/cloud/mod.rs` or route registration module
- Test: `backend/tests/cloud_office_import.rs`

**Interfaces:**
- Consumes: `prepare_office_import` from Task 1, existing cloud file lookup, media writer, and `CreateMode::Unique`.
- Produces: `POST /cloud/api/office/import/prepare`, `POST /office/api/import/prepare`, and matching `.../import/create` actix-web handlers with `{fileId}`, `{fileId, body, media}`.

- [ ] **Step 1: Write failing route tests**

Assert prepare returns HTML and creates no file, create writes media beside the source and creates `.paper`/`.slides` uniquely, and create rejects invalid/missing input and oversize media without leaving files.

- [ ] **Step 2: Run the route test target and verify red**

- [ ] **Step 3: Implement handlers and wire routes**

Return explicit HTTP error responses instead of swallowing failures; do not add axum. Ensure create parses the returned media map and writes only safe basenames under the source directory.

- [ ] **Step 4: Run the route tests and fix failures**

- [ ] **Step 5: Refactor and rerun**

### Task 3: Browser DOM-to-MDX conversion

**Files:**
- Create: `admin-ui/app/src/cloud/office/html-to-mdx.ts`
- Test: `admin-ui/app/tests/office-import.browser.ts`

**Interfaces:**
- Consumes: consolidated HTML from Task 1 and `escapeText` from `admin-ui/app/src/mdx/escape.ts`.
- Produces: `htmlToMdx(html): { body: string; media: Record<string, string>; problems: string[] }`.

- [ ] **Step 1: Write failing browser tests for DOCX, PPTX, XLSX, and ODF conversions**

Assert expected MDX substrings in order, no literal `<w-t`, no stale disclaimer, shared strings resolved, three slides retained, speaker notes retained, and `problems` captures unsupported content.

- [ ] **Step 2: Run `test:browser` narrowed to the new file and verify red**

- [ ] **Step 3: Implement one DOM walk with format-specific emitters**

Use `escapeText`, preserve headings/runs/lists/tables/links/figures/notes/fields, and return decoded media base64.

- [ ] **Step 4: Run the browser test and fix failures**

- [ ] **Step 5: Refactor and rerun**

### Task 4: Wire the import UI to the two-step API

**Files:**
- Modify: `admin-ui/app/src/cloud/office/import.tsx`
- Test: `admin-ui/app/tests/office-import.browser.ts`

**Interfaces:**
- Consumes: `htmlToMdx` and `parseMdx(body, "mdx")`.
- Produces: an error-first flow that only navigates after a successful create response.

- [ ] **Step 1: Extend browser tests to assert prepare, validation-before-create, create failure, and navigation-after-success**

- [ ] **Step 2: Run the browser test and verify red**

- [ ] **Step 3: Replace the swallowed-error flow**

Call prepare, convert, validate with `parseMdx`, reject oversize MDX with a clear message, call create, and only then navigate to the returned id.

- [ ] **Step 4: Run the browser test and fix failures**

- [ ] **Step 5: Refactor and rerun**

### Task 5: Fixtures and Nix assertions

**Files:**
- Create: `nix/tests/fixtures/office-import/*`
- Create: `nix/tests/office-import.nix`
- Modify: `flake.nix`
- Modify: `nix/tests/office.nix`
- Modify: `nix/tests/office-cloud.nix`

**Interfaces:**
- Consumes: prepared fixtures and the Rust/browser conversion pipeline.
- Produces: a narrow check that asserts ordered MDX substrings and no forbidden output.

- [ ] **Step 1: Write the failing Nix check with small checked-in ZIP fixtures**

Include DOCX headings/marks/list/table/image/link/footnote, PPTX three ordered slides with notes, XLSX two sheets/shared strings/numbers/formula, and ODF content.

- [ ] **Step 2: Run the new check and verify red**

- [ ] **Step 3: Add the check to `flake.nix` next to `losos-office-markdown` and `losos-office-paper`; replace stale assertions**

- [ ] **Step 4: Run the new and replaced checks**

- [ ] **Step 5: Refactor and rerun**

### Task 6: Gates and final verification

**Files:** none expected unless gates find defects.

- [ ] **Step 1: Run narrow Rust, browser, Nix, and format/type checks one at a time with bounded jobs**
- [ ] **Step 2: Run Bend validation: `bend guide`, `bend PROOF.bend`, and `nix build .#checks.x86_64-linux.losos-bend-proofs`; never weaken a law**
- [ ] **Step 3: Run the repository pre-push gates without skipping them**
- [ ] **Step 4: Re-read the acceptance list and report any check that could not be run**
