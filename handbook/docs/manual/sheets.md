---
title: LosOS Sheets
sidebar_position: 4.7
slug: /manual/sheets
---

# LosOS Sheets

LosOS Sheets is a spreadsheet that is also a database. In LosOS Cloud
at `https://<address>/cloud/files`, choose **New workbook** in the **New** menu; it
opens at `/sheets` with the new workbook selected. The box's search finds
LosOS Sheets and your workbooks by name. An edit in the grid is a database write,
and other people see it the next time they load the grid.

![LosOS Sheets with the workbook "Household budget" open on its sheet "Costs"; ribbon tabs File, Home, Edit, Insert, Format, Data, View and Help sit above a grid of columns Item (text), Qty (number), Price (number) and Subtotal (formula) with six cost rows and a Total row, then the empty columns E and F. The Subtotal cell of the first row is selected and the Formula bar shows =Qty*Price.](../img/sheets-grid.png)

## Workbooks, sheets and fields

A workbook is one database file in SQLite's format under
`/var/lib/losos-sheets`. Each sheet in it is a real SQL table: its columns
are typed fields and its rows are records. A field can be `text`, `number`,
`boolean`, `date`, `formula`, `mdx` or `any`. The human names you give fields are
stored as data; the SQL columns have generated names, so a name you type
cannot become a statement.

The box reads and writes workbooks with Turso's engine, which runs inside
LosOS Sheets and sends nothing to Turso. A workbook that an older version
made with SQLite is taken over the first time LosOS Sheets reads it, and the
old file stays beside it as `<workbook-id>.db.before-turso`.

Use **New workbook**, **Add sheet** and **Add column** to make one. A cell
is saved when you leave its input.

## Empty columns and rows

A sheet shows the columns A to Z and a hundred rows, also when nothing is in
them. The empty ones are only on your screen: opening a sheet, scrolling and
choosing a cell write nothing to the box, and an export leaves them out. The
first value, style, merge or name you put into an empty column makes it, as a
column of the kind `any`, which takes numbers, text and formulas. Undo takes
such a column away again once nothing is left in it. When two people write in
the same empty column at the same time, both values land in one column.

Past Z, more columns and rows appear as you move or paste further, up to 256
columns. The page draws only the cells in view, so a long sheet scrolls like a
short one. A change is on the page at once and then goes to the box. If the box
refuses it, the page says why, and what you typed stays in the cell.

## Formulas

A formula starts with `=`, for example `=Qty*2`, `=SUM(Qty2:Qty9)`
or `=IF(Qty>10;"many";"few")`. A column goes by its name or by its letter,
as in `=B2*2`. The same small grammar is used in the box and
in the browser: the browser evaluates it in WebAssembly so the grid can show
a value while you type, and the service checks that it translates to a
single SQL expression before storing it. Only `SUM`, `AVG`, `MIN`, `MAX`,
`COUNT`, `ABS`, `ROUND`, `POWER`, `LEN`, `UPPER`, `LOWER`, `COALESCE` and
`IF` exist, plus arithmetic, comparisons and `&` for joining text. A cell
that cannot be expressed is refused; it is never run as SQL or JavaScript.

Click a cell of formulas to see its formula instead of its result. As you
type, the page suggests columns and functions and marks what is wrong
([Help while you write code](../reference/code-editors.md)). Enter saves and
goes down, Escape keeps the old formula. A formula reads only what was typed
into a cell, so it cannot use the result of another formula.

## MDX cells

An `mdx` cell holds MDX source. The page renders it with the same
`losos-mdx` crate the box uses, compiled to WebAssembly: a fixed set of
components, no expressions or imports, and an allowlist of tags,
attributes and URL schemes. A `<script>`, an event handler or a
`javascript:` link cannot reach the page. Choose **Edit MDX** on a cell to
change its source.

## Bringing spreadsheets in

In the page, **Import Excel** takes an `.xlsx`, `.xlsm` or `.xls` file.
Sheet names, headers, typed columns, values and formulas are converted; a
formula the grammar cannot express is kept as its text and listed under
**Import notes**. An `.xls` formula is imported as its cached value because
that format stores formula tokens rather than source text; save as `.xlsx`
to translate them. A file with more than 2,000,000 cells, or that unpacks
to more than 256 MB, is refused.

The same import is also a command on the box:

```sh
losos-sheets import-excel budget.xlsx --root /var/lib/losos-sheets --name Budget
```

It prints the new workbook's id and one line per note. The server offers
the same conversion at `POST /sheets/api/import/excel`.

## Exporting to Excel and OpenDocument

The ribbon's **Export Excel (.xlsx)** and **Export OpenDocument (.ods)**
download the whole workbook, one sheet per tab, with field names as the
first row. Formulas are exported as their computed values; MDX cells are
exported as their source text. Charts, merges and styles are not exported.

In a CSV export, text that another program could run as a formula, such as
`=1+1`, starts with an apostrophe. Numbers stay as they are.

On the box:

```sh
losos-sheets export-xlsx <workbook-id> --root /var/lib/losos-sheets --out budget.xlsx
losos-sheets export-ods <workbook-id> --root /var/lib/losos-sheets --out budget.ods
```

The server offers the same downloads at
`GET /sheets/api/workbooks/<id>/export.xlsx` and
`GET /sheets/api/workbooks/<id>/export.ods`.

## The native `.sheets` file

**Export .sheets** downloads a workbook as `<id>.sheets`; **Import
.sheets** reads one back. A `.sheets` file is a `tar.xz` archive with three
members:

| Member | What it contains |
| ------ | --------------- |
| `manifest.json` | format version, workbook name and sheet ids |
| `workbook.db` | the database, which SQLite can open |
| `document.mdx` | every MDX cell, tagged by sheet, column and row |

On the box:

```sh
losos-sheets export <workbook-id> --root /var/lib/losos-sheets --out budget.sheets
losos-sheets import-sheets budget.sheets --root /var/lib/losos-sheets
```

Import deliberately accepts only archives of this form. An archive is refused
if a member is not one of those three names, is absolute or contains `..`, is
not a regular file, or exceeds the size and entry-count caps. The database is
checked for a SQLite header before it is written, and every MDX cell is passed
through the sanitizer first. Nothing in the file is executed. A
damaged database, or one that another program made with `auto_vacuum`, is
refused, and no workbook is made from it.

To check an MDX cell from a terminal:

```sh
losos-sheets render-mdx cell.mdx
```

The module is on by default (`losos.sheets.enable`). It runs as the
unprivileged `losos-sheets` user on a Unix socket that only nginx's group can
open, behind LosOS Login. Its state is under `/var/lib/losos-sheets`, which is
on the encrypted persistent volume.
