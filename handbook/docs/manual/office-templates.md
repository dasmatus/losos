---
title: Document templates
sidebar_position: 4.65
slug: /manual/office-templates
---

# Document templates

**Store › Templates** offers LosOS Office templates for letters, academic
papers and company paperwork, each laid out after a national standard or the
style guide people in that country are asked to follow, and, for companies, the
details each country's law requires. **Install** puts a copy (`.tmplt`) in **Templates/&lt;country&gt;**
in your LosOS Cloud, where LosOS Office opens it. Installing again keeps the
copy you have, so your changes to a template are never overwritten. The
templates come with the box; listing and installing them connects to nothing
outside it.

![Store, Templates showing Letters and applications with DIN 5008 Form B, Uradny list STN 01 6910 and ONORM A 1080 alongside Install buttons, plus Academic work and For companies sections.](../img/store-templates.png)

## Letters and applications

| Template | Country | Layout |
|---|---|---|
| Letter, DIN 5008 Form B | Germany | A4; letterhead 45 mm; address field 85 × 45 mm, 20 mm from the left and 45 mm from the top, with a 17.7 mm notation zone; information block from 125 mm; margins 25 mm left and 20 mm right; fold marks at 105 and 210 mm, hole mark at 148.5 mm; subject in bold without the word "Betreff"; date as 2026-12-14. |
| Letter, DIN 5008 Form A | Germany | As Form B with the 27 mm letterhead: everything below it 18 mm higher, fold marks at 87 and 192 mm. |
| Letter, ÖNORM A 1080 | Austria | Letterhead 25 mm; left margin 24 mm; place and date right-aligned with the month written out; subject without a label two lines below; paragraph spacing about half the font size; page numbers as "- 2 -". |
| Úradný list, STN 01 6910 | Slovakia | Margins 25 mm left, at least 15 mm right, at least 25 mm top; 12 pt upright type, single spacing, justified; reference line with tab stops at 5, 9 and 13.5 cm; date as 14. 12. 2026; subject in bold; signature in the right half; attachments and copies below. |
| Žiadosť občana, STN 01 6910 | Slovakia | A letter from a person to an office: the sender at the top, the office's address, place and date, subject, signature. |
| Obchodní dopis, ČSN 01 6910 | Czechia | Left and right margins 25 mm; single spacing, justified; reference line; subject in bold without a period; salutation ending in a comma. |
| Business letter, block format | United States | US Letter; one-inch margins; every line flush left; single spaced with a blank line between paragraphs; room to sign. |
| Memo | United States | US Letter; To, From, Date and Subject lines; no salutation or close. |
| Business letter, UK | United Kingdom | A4; fully blocked; open punctuation; the long date (14 December 2026); "Yours sincerely" or "Yours faithfully". |

## Academic work

| Template | Country | Layout |
|---|---|---|
| Záverečná práca, STN ISO 7144 | Slovakia | A4; 35 mm left (25 mm and 10 mm for binding), 25 mm elsewhere; 12 pt, 1.5 spacing, justified; title page counted but unnumbered; chapters numbered 1, 1.1, 1.1.1, each first-level chapter on a new page; references after STN ISO 690. |
| Závěrečná práce, ČSN ISO 7144 | Czechia | A4; binding margin 35 mm, outer 15 mm, top 25 mm, bottom 20 mm; 12 pt, 1.5 spacing; references after ČSN ISO 690. |
| Student paper, APA 7 | United States | US Letter; one-inch margins; double spaced; 12 pt Times New Roman; page number top right on every page; bold centred title page; half-inch paragraph indent; References. |
| Paper, MLA 9 | United States | US Letter; one-inch margins; double spaced; surname and page number top right; heading block on the first page instead of a title page; Works Cited. |

A university or office may set rules of its own on top of a standard; where
they differ, theirs apply. The figures in the tables are part of each
template's front matter (`page:`, `headings:` and, for letters, `letter:`), so
a copy can be changed to match.

## For companies

Invoices and company letters contain the details the law requires a company to
print. The figures in each invoice are an example and add up; replace them with
yours. Where VAT is not charged, the invoice has the line the law requires
instead (reverse charge, exempt supply).

| Template | Country | What it contains |
|---|---|---|
| Faktúra | Slovakia | Every item of § 74 (1) of Act 222/2004 on VAT: both parties' names, addresses and VAT numbers, serial number, dates of issue and supply, quantity and kind, unit price without VAT, discounts, tax base, rate and VAT in euros; the register entry of § 3a of the Commercial Code. |
| Faktura – daňový doklad | Czechia | The items of § 29 of Act 235/2004 on VAT: both parties and their tax numbers, document number, dates of issue and taxable supply, scope, unit price, base, rate and tax; the register entry of § 435 of the Civil Code. |
| Rechnung | Germany | The details of § 14 (4) UStG: both full names and addresses, tax or VAT number, invoice number, dates of issue and supply, quantity and kind, net amount per rate, rate and tax; the GmbH footer of § 35a GmbHG (seat, register court, HRB number, managing directors). |
| Rechnung, Österreich | Austria | A full invoice over 400 euros after § 11 (1) UStG 1994, with the buyer's UID number once it is over 10,000 euros; the footer of § 14 UGB (seat, Firmenbuch number and court). |
| VAT invoice, UK | United Kingdom | The particulars of regulation 14 of the VAT Regulations 1995 as HMRC lists them in VAT Notice 700/21: number, time of supply, VAT number, description, rate, net, VAT and total in sterling. |
| Invoice, US | United States | No federal law sets an invoice's contents; this follows common practice: number, dates, terms, due date and state sales tax on a line of its own. |
| Geschäftsbrief einer GmbH | Germany | The DIN 5008 Form B letter with the details of § 35a GmbHG and § 37a HGB. |
| Geschäftsbrief, Österreich | Austria | The ÖNORM A 1080 letter with the details of § 14 UGB. |
| Obchodný list spoločnosti | Slovakia | The STN 01 6910 letter with the name, seat, IČO and register entry of § 3a of the Commercial Code. |
| Obchodní dopis společnosti | Czechia | The ČSN 01 6910 letter with the name, seat, IČO and register entry of § 435 of the Civil Code. |
| Company letter, UK | United Kingdom | The blocked UK letter with the registered name, number, office and part of the UK, after s. 82 of the Companies Act 2006 and regulations 24 and 25 of SI 2015/17. |

A rate, threshold or required detail can change with the law; check the
current text before relying on a template, or ask your accountant.

## Letter blocks

A letter template places its address window, information block and sender line
with `<LetterPart part="…">` blocks. The template's `letter:` key sets where
each one is, measured from the edge of the sheet, so the address is in the
window of a DL or C6/5 envelope when the page is printed at 100 %. The fold and
hole marks are drawn on the page and printed at the left edge.

## Sources

The standards themselves are sold by their national bodies (DIN, Austrian
Standards, ÚNMS SR, ÚNMZ/ČAS). The measurements above follow these public
summaries of them:

- DIN 5008 and DIN 676: Haufe Akademie, *DIN 5008*; Forum Wirtschaftsdeutsch,
  *Die Anschrift gemäß DIN 676*; Bavarian AGO, Annex 2 (Form A and Form B).
- ÖNORM A 1080: OMC, *Layoutgestaltung nach ÖNORM A 1080*.
- STN 01 6910: *STN 01 6910 Pravidlá písania a úpravy písomností* (summary of
  the standard's changes); *Normalizovaná úprava písomností*, teaching text
  for the 2023 revision.
- ČSN 01 6910: Ústav pro jazyk český AV ČR, *Otázky a odpovědi k ČSN 01 6910
  (2014)*; *Formální úprava dopisu dle normy*, teaching text.
- US letters and memos: Purdue OWL, *Basic Business Letters*.
- UK letters: UsingEnglish, *Business letter format*; University of Twente,
  *English style guide: closing lines*.
- APA 7: APA Style, *Student paper setup*. MLA 9: MLA Handbook, 9th edition,
  as summarised by university writing centres.
- Theses: STN ISO 7144 and ČSN ISO 7144; Masaryk University directive
  9/2014; the Slovak universities' thesis guidelines (Žilina, Prešov).
- Company paperwork: Act 222/2004 Coll. on VAT § 74 and Commercial Code § 3a
  (Slovakia); Act 235/2004 Coll. on VAT § 29 and Civil Code § 435
  (Czechia); UStG § 14 Abs. 4, GmbHG § 35a and HGB § 37a (Germany);
  UStG 1994 § 11 and UGB § 14 (Austria); VAT Regulations 1995 reg. 14,
  HMRC VAT Notice 700/21, Companies Act 2006 s. 82 and SI 2015/17 (United
  Kingdom).
