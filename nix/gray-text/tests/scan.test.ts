import { expect, test } from "bun:test";
import { GrayText } from "../scan.ts";

class Case {
  static count(source: string, path = "admin-ui/app/src/a.tsx"): number {
    return new GrayText().scan(path, source).length;
  }
}

test("words in gray are found", () => {
  expect(Case.count(`<p className="text-muted">{t("a.b")}</p>`)).toBe(1);
  expect(Case.count(`<p className="text-faint">{when}</p>`)).toBe(1);
  expect(Case.count(`<div className="text-muted"><span>{t("a.b")}</span></div>`)).toBe(1);
  expect(Case.count(`<p className={cn("text-[12px]", on ? "text-ink" : "text-muted")}>Files</p>`)).toBe(1);
});

test("words drawn by a component of their own are found", () => {
  expect(Case.count(`<p className="text-muted"><Masked text={said} /></p>`)).toBe(1);
  expect(Case.count(`<span className="text-muted">{on ? <JobPlace job={job} /> : null}</span>`)).toBe(1);
  expect(Case.count(`<span className="text-muted"><Chevron /></span>`)).toBe(0);
});

test("an icon may be gray", () => {
  expect(Case.count(`<KeylineIcon icon={Rss} className="text-muted" />`)).toBe(0);
  expect(Case.count(`<button aria-label={t("a.b")} className="text-muted"><KeylineIcon icon={X} /></button>`)).toBe(0);
  expect(Case.count(`<span className="text-muted">{on && <KeylineIcon icon={X} />}</span>`)).toBe(0);
});

test("a child with a colour of its own is not gray", () => {
  expect(Case.count(`<div className="text-muted"><p className="text-ink">{t("a.b")}</p></div>`)).toBe(0);
  expect(Case.count(`<span className="text-muted"><X /><span className="sr-only">{t("a.b")}</span></span>`)).toBe(0);
});

test("placeholders and controls that are off may be gray", () => {
  expect(Case.count(`<input className="placeholder:text-faint disabled:text-faint" />`)).toBe(0);
  expect(Case.count(`<div className={cn("p-1", disabled === true && "bg-sunk text-faint")}>{t("a.b")}</div>`)).toBe(0);
});

test("a list of classes says text-glyph for an icon", () => {
  expect(Case.count(`const look = { ghost: "text-muted" };`)).toBe(1);
  expect(Case.count(`const look = { icon: "text-glyph" };`)).toBe(0);
  expect(Case.count(`<p className="text-glyph">{t("a.b")}</p>`)).toBe(1);
});

test("Rust pages and styles are read too", () => {
  const rust = "backend/plugins/page/src/ui.rs";
  expect(Case.count(`el("p").class("text-muted").text(&said)`, rust)).toBe(1);
  expect(Case.count(`ui::icon(icons::X, 16, "text-muted")`, rust)).toBe(0);
  expect(Case.count(".lede { color: var(--muted, #94a2b0); }", "backend/src/signon/page/login.css")).toBe(1);
  expect(Case.count(".a::placeholder { color: var(--faint); }", "admin-ui/app/src/a.css")).toBe(0);
});
