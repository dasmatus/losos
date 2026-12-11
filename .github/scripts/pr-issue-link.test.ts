import { expect, test } from "bun:test";

import {
  addClosingReference,
  findPrBodyMarker,
  hasClosingReference,
  hasIssueBodyMarker,
  issueBodyMarker,
  prBodyMarker,
  renderIssueBody,
  stripCodeSegments,
} from "./pr-issue-link";

const repo = "dasmatus/losos";

const keywords = ["close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved"] as const;

test("every closing keyword matches, in any case, with an optional colon", () => {
  for (const keyword of keywords) {
    expect(hasClosingReference(`${keyword} #1`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword.toUpperCase()} #1`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword} #12`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword}: #12`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword}:#12`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword} #12 `, repo)).toBe(true);
  }
});

test("references in the same repository count in all three forms", () => {
  expect(hasClosingReference("Closes #7", repo)).toBe(true);
  expect(hasClosingReference("Closes dasmatus/losos#7", repo)).toBe(true);
  expect(hasClosingReference("Closes dasmatus/losos#7", repo)).toBe(true);
  expect(hasClosingReference("Fixes Dasmatus/Losos#7", repo)).toBe(true);
  expect(hasClosingReference("Fixes dasmatus/losos#7", repo)).toBe(true);
  expect(hasClosingReference("Resolved https://github.com/dasmatus/losos/issues/7", repo)).toBe(true);
  expect(hasClosingReference("Resolved https://github.com/Dasmatus/Losos/issues/7", repo)).toBe(true);
  expect(hasClosingReference("Closes: https://github.com/dasmatus/losos/issues/7", repo)).toBe(true);
});

test("a bare Closes # with no number does not count", () => {
  expect(hasClosingReference("Closes #", repo)).toBe(false);
  expect(hasClosingReference("Closes # ", repo)).toBe(false);
  expect(hasClosingReference("Closes #   ", repo)).toBe(false);
  expect(hasClosingReference("Closes #x", repo)).toBe(false);
  expect(hasClosingReference("Closes #0", repo)).toBe(false);
  expect(hasClosingReference("Closes #1x", repo)).toBe(false);
  expect(hasClosingReference("Closes #-1", repo)).toBe(false);
  expect(hasClosingReference("Closes #1.2", repo)).toBe(false);
  expect(hasClosingReference("Closes #1.", repo)).toBe(true);
});

test("a plain mention without a keyword does not count", () => {
  expect(hasClosingReference("#1", repo)).toBe(false);
  expect(hasClosingReference("see #1 for background", repo)).toBe(false);
  expect(hasClosingReference("dasmatus/losos#1", repo)).toBe(false);
  expect(hasClosingReference("https://github.com/dasmatus/losos/issues/1", repo)).toBe(false);
  expect(hasClosingReference("the issue was closed by #1", repo)).toBe(false);
});

test("keywords inside a word do not count", () => {
  expect(hasClosingReference("Unclosed #1", repo)).toBe(false);
  expect(hasClosingReference("SomethingCloses #1", repo)).toBe(false);
  expect(hasClosingReference("Closesx #1", repo)).toBe(false);
  expect(hasClosingReference("prefixfixes #1", repo)).toBe(false);
  expect(hasClosingReference("resolvedness #1", repo)).toBe(false);
});

test("references to other repositories do not count", () => {
  expect(hasClosingReference("Closes other/repo#1", repo)).toBe(false);
  expect(hasClosingReference("Closes dasmatus/losos-extra#1", repo)).toBe(false);
  expect(hasClosingReference("Closes dasmatus#1", repo)).toBe(false);
  expect(hasClosingReference("Closes https://github.com/other/repo/issues/1", repo)).toBe(false);
  expect(hasClosingReference("Closes https://github.com/dasmatus/losos-extra/issues/1", repo)).toBe(false);
  expect(hasClosingReference("Closes https://example.com/dasmatus/losos/issues/1", repo)).toBe(false);
  expect(hasClosingReference("Closes http://github.com/dasmatus/losos/issues/1", repo)).toBe(false);
});

test("references inside fenced code blocks do not count", () => {
  expect(hasClosingReference("```\nCloses #1\n```", repo)).toBe(false);
  expect(hasClosingReference("```md\nCloses #1\n```", repo)).toBe(false);
  expect(hasClosingReference("~~~\nCloses #1\n~~~", repo)).toBe(false);
  expect(hasClosingReference("```\nCloses #1\n```\n\nCloses #2", repo)).toBe(true);
  expect(hasClosingReference("```\nCloses #1\n```\n\nCloses #1", repo)).toBe(true);
  expect(hasClosingReference("```\nnot code\n```\n\nCloses #1", repo)).toBe(true);
  expect(hasClosingReference("```\nCloses #1", repo)).toBe(false);
  expect(hasClosingReference("```\n```\n```\nCloses #1\n```", repo)).toBe(false);
});

test("references inside inline code do not count", () => {
  expect(hasClosingReference("`Closes #1`", repo)).toBe(false);
  expect(hasClosingReference("``Closes #1``", repo)).toBe(false);
  expect(hasClosingReference("`Closes #1` and `fix #2`", repo)).toBe(false);
  expect(hasClosingReference("`Closes #1`\n\nCloses #2", repo)).toBe(true);
  expect(hasClosingReference("Closes `#1`", repo)).toBe(false);
  expect(hasClosingReference("Closes `x` #1", repo)).toBe(false);
  expect(hasClosingReference("Closes `x`#1", repo)).toBe(false);
});

test("code stripping keeps surrounding text and inserts no false joins", () => {
  expect(stripCodeSegments("a `x` b")).toBe("a \x00 b");
  expect(stripCodeSegments("```\nx\n```")).toBe("\x00\n\n");
  expect(stripCodeSegments("Closes `x`#1")).not.toMatch(/Closes\s+#1/);
});

test("marker for an issue created for this pull request", () => {
  expect(issueBodyMarker(12)).toBe("<!-- losos-pr-issue-link: pr #12 -->");
  expect(hasIssueBodyMarker("hello\n<!-- losos-pr-issue-link: pr #12 -->\nworld", 12)).toBe(true);
  expect(hasIssueBodyMarker("<!-- losos-pr-issue-link: pr #12 -->", 123)).toBe(false);
  expect(hasIssueBodyMarker("<!-- losos-pr-issue-link: pr #12x -->", 12)).toBe(false);
  expect(hasIssueBodyMarker("<!-- losos-pr-issue-link: pr #12 -->", 1)).toBe(false);
  expect(hasIssueBodyMarker("", 12)).toBe(false);
});

test("marker in the pull request body names the issue number", () => {
  expect(prBodyMarker(34)).toBe("<!-- losos-pr-issue-link: issue #34 -->");
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #34 -->")).toBe(34);
  expect(findPrBodyMarker("x\n<!-- losos-pr-issue-link: issue #34 -->\ny")).toBe(34);
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #34 -->\n<!-- losos-pr-issue-link: issue #35 -->")).toBe(34);
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: pr #34 -->")).toBeNull();
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #x -->")).toBeNull();
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #0 -->")).toBeNull();
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #3x -->")).toBeNull();
  expect(findPrBodyMarker("Closes #34")).toBeNull();
  expect(findPrBodyMarker("")).toBeNull();
});

test("created issue body names and links the pull request without copying its body", () => {
  const body = renderIssueBody(12, repo);
  expect(body).toContain("Tracks pull request #12.");
  expect(body).toContain("https://github.com/dasmatus/losos/pull/12");
  expect(body).toContain(issueBodyMarker(12));
  expect(body).not.toContain("Closes");
});

test("a bare template Closes # line is replaced in place", () => {
  expect(addClosingReference("Closes #", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes #   ", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes #\t", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes # \nrest", 5)).toBe("Closes #5\nrest");
  expect(addClosingReference("Closes #   \nrest", 5)).toBe("Closes #5\nrest");
  expect(addClosingReference("Closes #\r\nrest", 5)).toBe("Closes #5\r\nrest");
  expect(addClosingReference("Closes #   \r\nrest", 5)).toBe("Closes #5\r\nrest");
});

test("replacement happens on the template's own line only, at line start", () => {
  expect(addClosingReference("Closes #", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes #\n", 5)).toBe("Closes #5\n");
  expect(addClosingReference("intro\n\nCloses #\n\noutro", 5)).toBe("intro\n\nCloses #5\n\noutro");
  expect(addClosingReference("Closes #\nCloses #", 5)).toBe("Closes #5\nCloses #");
  expect(addClosingReference(" Closes #", 5)).toBe(" Closes #\n\nCloses #5");
  expect(addClosingReference("Closes # x", 5)).toBe("Closes # x\n\nCloses #5");
  expect(addClosingReference("closes #", 5)).toBe("closes #\n\nCloses #5");
});

test("otherwise a Closes line is appended, nothing else moves", () => {
  expect(addClosingReference("Hello", 5)).toBe("Hello\n\nCloses #5");
  expect(addClosingReference("Hello\n", 5)).toBe("Hello\n\n\nCloses #5");
  expect(addClosingReference("Hello   \n\nworld ", 5)).toBe("Hello   \n\nworld \n\nCloses #5");
  expect(addClosingReference("Hello\r\n", 5)).toBe("Hello\r\n\n\nCloses #5");
  expect(addClosingReference("Closes #1", 5)).toBe("Closes #1\n\nCloses #5");
  expect(addClosingReference("Closes #x", 5)).toBe("Closes #x\n\nCloses #5");
  expect(addClosingReference("x Closes #", 5)).toBe("x Closes #\n\nCloses #5");
});

test("a bare Closes # inside a code block is not rewritten in place", () => {
  expect(addClosingReference("```\nCloses #\n```", 5)).toBe("```\nCloses #\n```\n\nCloses #5");
  expect(addClosingReference("```\nCloses #\n```\nCloses #", 5)).toBe("```\nCloses #\n```\nCloses #5");
});
