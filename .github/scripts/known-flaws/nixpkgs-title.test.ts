import { expect, test } from "bun:test";
import { NixpkgsTitle } from "./nixpkgs-title.ts";

test("knows a package by its name, also inside a set", () => {
  const title = new NixpkgsTitle("psycopg2");
  expect(title.words()).toEqual(['in:title "psycopg2"']);
  expect(["psycopg2: 1 -> 2", "python3Packages.psycopg2: 1 -> 2"].every((text) => title.fits(text))).toBe(true);
  expect(["python3Packages.types-psycopg2: 1 -> 2", "fix psycopg2", "odoo: psycopg2: pin"].some((text) => title.fits(text))).toBe(false);
});

test("finds the kernel's updates, which come in batches", () => {
  const title = new NixpkgsTitle("linux");
  expect(title.words()).toEqual(['in:title "linux"', 'in:title "kernel updates for"']);
  expect(title.fits("Kernel updates for 2026-12-30")).toBe(true);
  expect(title.fits("jool: fix on linux: 6.18")).toBe(false);
});
