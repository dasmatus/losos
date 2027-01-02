---
title: Office documents
sidebar_position: 4.6
slug: /manual/office
---

# Office documents

![Documents, LosOS Office's list: the documents in the box's LosOS Office folder, with when each changed and its size.](../img/office.png)

LosOS Office opens documents in the browser and saves them back on the box.
Documents are written in the box's own formats: Markdown (`.md`), LosOS
Office documents (`.paper`) and presentations (`.slides`). Several people can
work in one document at the same time, and each sees where the others are
typing. The editors are LosOS's own and run on the box itself. Documents
never leave it.

It edits these types in place:

| Kind | Types |
|---|---|
| Text | `.md`, `.markdown`, `.paper` |
| Presentations | `.slides` |

Older Microsoft and OpenDocument formats are not edited in place. Opening
one offers to import it into a native copy:

| Imported formats | Native copy |
| --- | --- |
| `.odt`, `.docx`, `.docm`, `.dotx`, `.txt`, `.ods`, `.xlsx`, `.xlsm`, `.xlsb`, `.csv` | `.paper` document |
| `.odp`, `.pptx`, `.pptm`, `.ppsx`, `.odg` | `.slides` presentation |

The import keeps the text, headings, lists, tables and pictures it can read,
and leaves the original file untouched.

It shows PDF files without changing them, and Office does not open Visio
drawings or Apple's Pages, Numbers and Keynote files.

Macros in `.docm`, `.xlsm` and `.pptm` files never run: the import reads only
the document's text and structure, and the box has no legacy office engine to
run them.

## Turning it on

Nothing needs turning on: the native editors are part of the box's web app and
run whenever you sign in. A separate `losos-office` service exists only for
the standalone folder view below: set `losos.office.folder` and switch on
`losos.office.enable` under **Settings → Advanced** to run it.

## Opening a document

In LosOS Cloud, click a document's name. It opens in LosOS Office across
the whole width of the page, under the box's top bar, at
`/cloud/office/` followed by the file's number, so the address can be
bookmarked or sent to someone who may open the file too.

Two bars sit above the document, drawn like the rest of LosOS. The first
has a back button, the document's name and whether your changes are saved
on the box yet, the people who are in the document with you, the zoom,
**Download as PDF** and **Save**. The second has the tools used most: undo and
redo, the paragraph style and the font size, bold, italic, underline, lists,
alignment, links, tables and comments. A presentation gets new slides and
**Present** instead. Everything else is in the document's right-click menu.

The bars follow the box's light or dark theme. The pages of a document stay
white in both, as they print. A document you may only read opens with a
**Read only** label and no formatting bar. The editor works on the box's
https address, the same one LosOS Login uses; a page opened over http switches
to it first.

The editor saves as you work and when you leave, and **Save** writes your
changes at once. In LosOS Cloud each save keeps the earlier contents as a
version of the file, and your computers' sync apps download the new one.

![A text document open in LosOS Office: the box's bars above it with the back button, the name, the zoom, Download as PDF and Save, then the formatting bar.](../img/office-document.png)

### Native documents and presentations

LosOS's own `.paper` documents and `.slides` presentations open in the editor the box draws. One strip above the page holds every tool once: undo, redo and find, the paragraph style, bold, italic and the other marks, lists, the **Insert** menu (a table, picture, chart, equation, callout, page break, footnote, comment or speaker notes), page setup or the slide layout, the comments and slides panels, and zoom. Printing, exporting a PDF and presenting sit beside the document's name. While a document is open, the command palette (**Ctrl Shift P**) lists the same actions, and a few the strip leaves out, such as find and replace or moving a slide.

To comment on a passage, select it and press **Comment** in the bar that appears over it, then write the comment and press Enter. In a document the comment also goes to the document's room in LosOS Chat with a link back to the passage. The **Comments** panel beside the page lists every comment; **Resolve** takes one off once it is dealt with.

**Publish**, beside the document's name, puts a document on your blog or starts a forum topic with it. The first heading becomes the title, and you can change it before the document is published.

**Ctrl F** finds words on the page. The bar counts the matches, moves to the next or previous one and replaces one or all of them. Matches are highlighted on the page and are not written into the file. A strip at the bottom counts words, characters and pages or slides, and shows the current zoom. Zoom runs from 50% to 200%, and the page keeps its proportions.

Marked text gets a small bar like the one in Notes: formatting, links, mentions, copy and **Ask AI** on the box, whose answer can replace the selection. Ask AI in LosOS Office is the AI feature that works; it shows once the master switch on [Settings → AI](./ai.md) is off. Right-click on the page for the same actions, plus find, page setup and print. **Ctrl /** opens the shortcut sheet. **Ctrl Alt 1** to **Ctrl Alt 4** make headings, **Ctrl 0** makes body text, **Ctrl Shift 7** and **Ctrl Shift 8** make lists, **Ctrl H** opens find and replace, **Ctrl M** makes a slide, **Ctrl Shift D** duplicates it, and **F** in the slide strip presents.

In a presentation, right-click a slide in the strip to make a new one, duplicate it, move it up or down, or delete it. The layout select under Format changes the slide the cursor is in. **Present** fills the screen with the current slide and nothing else.

With a second screen, the slides go to the bigger one and the presenter view stays on the other: this slide and the next, your notes and the time. The first time, the browser asks whether LosOS may see your screens; choose **Allow**. Click the presenter view to change the slides from its window. On some Linux desktops (those on Wayland, Hyprland among them) a browser may not choose the screen. There the slides open in a window of their own: move it to the other screen and click it once. In Firefox and Safari, press **P** while presenting to get that window. The LosOS app on a computer needs none of this: it puts the slides on the other screen by itself.

With one screen, press **N** to see the next slide, your notes and the time, and **N** again to hide them.

### Charts

**Insert → Chart** puts a bar chart with sample values on the page. Select it and the bar under the ribbon edits it: **Values** are one entry per label, `Jan: 4; Feb: 7; Mar: 5`, with several numbers per label for several series (`Jan: 4 6`) and their names in **Series names** (`Shop; Web`). **Chart** picks bars, a line, an area, a pie or a ring. A decimal comma works like a point.

A chart appears with an animation when it comes on screen, and in a presentation each time its slide is shown. When you change its values, an animation shows the change to the new ones. If your system is set to reduced motion, the chart appears finished and nothing moves. The box's own HTML of the document contains the finished chart, so it shows with scripts off and in an export.

In the file it is one line:

```mdx
<Chart type="bar" data="Jan: 4 3; Feb: 7 5" series="Shop; Web" title="Sales by month" />
```

### Numbered figures and cross-references

A picture, chart or table with a caption is numbered: **Figure 1**, **Table 1**, and **Listing 1** for code. The numbers follow the order on the page and change by themselves when something moves. In a Slovak document they read **Obr. 1** and **Tabuľka 1**, in a German one **Abbildung 1** and **Tabelle 1** (the document's language is `lang` in its properties).

**Insert → Numbered figure** puts a caption around the table or code block the cursor is in, or around the selected paragraphs. A caption goes under a picture and above a table or code. Give it a **Name for references** in the bar under the strip, and **Insert → Cross-reference** writes its number into the text as a link, kept up to date. **Insert → List of figures** and **List of tables** list every numbered item with its caption.

In the file they are components:

```mdx
See <Ref to="ports" />.

<Figure caption="Ports the box opens" id="ports">

| Port | Service |
| --- | --- |
| 443 | nginx |

</Figure>

<ListOfFigures kind="table" title="Tables" />
```

GitHub's Markdown works as written: tables, task lists (click a box to tick it), ~~strikethrough~~, footnotes, fenced code, and addresses like `https://…` or `name@host` that become links as you type them.

### Footnotes and PDF

**Insert → Footnote** cites a source. The citation is a small raised number, and the note's text goes at the foot of the page, under a short rule, the way Slovak papers set them ("pod čiarou"). Notes are numbered through the whole document in the order they are cited. A source cited twice gets two numbers, and its note is printed again under the second one, so every page has the notes of its own citations. On the screen the notes are at the end of the document under the same rule, with the same numbers; each note lists the numbers that cite it.

In the file a citation is a GitHub footnote:

```mdx
LosOS keeps the root in memory.[^handbook]

[^handbook]: LosOS Handbook. Impermanence. https://losos.dasmat.us/
```

**Export PDF**, beside **Print**, lays the document out on the box with real pages: the page size and margins from **Page setup**, each footnote at the foot of the page that cites it, and the table of contents with each heading's page number. Pictures beside the document or inside a packed one go in; pictures from other sites are left out. The PDF is made on the box by WeasyPrint, with no network, and downloads as the document's name with `.pdf`. **Print** stays the browser's own print, with the notes at the end.

### Templates and the page's look

A document's look is set in its properties at the top of the file: margins on each side, the font and its size, line spacing, justified or left-aligned text, paragraph indent, where the page number goes, a title page, and numbered chapters. **New template** makes a `.tmplt` file with a title page, a page break and a first chapter. Everything before the first page break is the title page: centred, its heading the largest line, and no page number on it, however many lines it gets.

```mdx
---
template: stn-01-6910
headings:
  numbered: true
---
```

`template` names either a built-in look (`stn-01-6910`, the Slovak rules for writing documents) or a template file in LosOS Cloud, given relative to the document's folder or from the root with a leading `/`. The template's properties apply first and the document's own override them, so a document can keep a template's margins and change only its font.

To start a document from a template, right-click the template and choose **New document from template**, or use the same item in the selection bar. An open template also offers **New document from this template** on its toolbar and in the command palette, and the **New** menu in LosOS Cloud lists templates from the current folder and the top-level `Templates` folder.

The new document is packed (`.paperx`). It starts with the template's text and copies its other properties (such as language), while its look continues to follow the template. Only the properties below are read from a template; a template cannot add a stylesheet or script.

| Property | Values |
| --- | --- |
| `page.margins` | `top`, `right`, `bottom`, `left` in mm, for example `25mm` |
| `page.font`, `page.fontSize`, `page.lineSpacing` | a font name, `12pt`, `1`, `1.5` or `2` |
| `page.align` | `left` or `justify` |
| `page.paragraph` | `indent` and `spacing`, for example `12.5mm` and `6pt` |
| `page.numbers` | `none`, `bottom-center`, `bottom-center-dashed`, `bottom-right`, `top-center` or `top-right` |
| `page.titlePage`, `page.firstPageNumber` | `true` or `false` |
| `headings` | `numbered`, `sizes` (such as `[16pt, 14pt, 12pt]`), `center`, `bold` and `pageBreakBefore`, the last level each applies to |

A table of contents leaves the title page out and starts at the chapters, with their numbers when they are numbered.


### Issues and boards from Repos

A document or a presentation can show issues from [LosOS Repos](issues.md) as they are now. **Insert → Issue** opens a search over the issues you may see: type a few words or a key, narrow it by project, state, person or label, and pick one. **Insert → Issue board** takes the same filters and adds every issue they match, as a list or as a column per state, with a title of your own. Select one in the page and **Change…** in the bar under the strip opens the search again.

Both are kept up to date. The page reads them again every half minute and whenever you come back to it, so a state, a title or a label changed in Repos shows without reopening the document. Each person sees them as Repos lets them: an issue you may not see shows its key and **Not available**, and nothing else of it, and a board leaves such issues out. A copy without script, such as a printout or an export, has a link to the issue or to the filtered list instead.

In the file they are self-closing elements:

```mdx
Waiting on <Issue id="LOS-12" />.

<Board project="LOS" state="open" assignee="me" label="bug" layout="board" title="My bugs" />
```

`state` takes `open`, `closed`, `backlog`, `unstarted`, `started`, `done` and `canceled`; `assignee` takes logins, `me` and `none`; `project`, `state`, `assignee` and `label` take several values separated by commas. `q` keeps search words and `limit` sets the most issues the board shows (50 by default).

## Working together

When a second person opens the same document, both of you are in the same
copy. Each sees the other's cursor and name, and each change shows up on
the other screen as it is made. The faces at the top show who has it open,
each edged in the colour of that person's cursor. Nobody waits for anyone to
finish, and one save keeps everyone's changes.

## Markdown documents and presentations

**New document** and **New presentation** in LosOS Cloud's **New** menu make
a Markdown file in the folder you are in, named *Untitled document* or
*Untitled presentation*, and open it in LosOS Office. Click the name at the
top to change it. Markdown files are LosOS's own, so they open like any other
document, and any `.md` file offers **Open in LosOS Office** in its right-click
menu. The same menu's **New workbook** opens a workbook in LosOS Sheets.

The toolbar above the editor covers the Markdown syntax that GitHub and
Obsidian both read: headings, inline formatting (bold, italic,
strikethrough, highlight, code, subscript, superscript, keys, hidden
comments), lists (bulleted, numbered, task), quotes, code blocks, inline
and display formulas, tables, folded sections, horizontal rules, callouts,
links, pictures, note links and embeds, tags, block link targets, footnotes
and properties.

Select text and click a button to apply a mark; click it again to remove
it. **Ctrl B**, **Ctrl I**, **Ctrl K** and **Ctrl E** work too.
Selected text also gets a small bar above it with the marks used most,
links, mentions and **Ask AI**; see
[the bar over a selection](admin-pages#the-bar-over-a-selection).

A document is written on the left and read on the right, drawn as Notes
draws it. **Write** and **Read** give either side the whole width. Links to
other notes and pictures are found in the same folder, or in the Obsidian
vault the file is in. Typing is shared like any LosOS Cloud text file:
everyone in the file types together and the box saves a moment after the
typing stops.

![The Markdown editor with the note Garden notes open: the formatting bar on top, the Markdown text written on the left and the same note drawn as it will read on the right, with Write, Both and Read above.](../img/office-markdown.png)

A presentation is a Markdown file with `slides: true` in its properties.
Each line of `---` starts a new slide. Every slide is laid out the same
way: the text in the middle, centred, and the pictures on the right. The
slides are listed on the left, and the slide the cursor is in is shown on
the right as it will look. **Present** shows it full screen; the arrow
keys, Space and Page Down move through it and Escape ends it. The PDF
button prints a document as pages, or a presentation one slide a page.

![A presentation in Office: the slides down the left, the Markdown in the middle, the current slide on the right, and the Present button](../img/office-slides.png)

## Packed documents \{#packed-documents}

A document, a presentation or a template can also be kept as **one packed
file**: `.paperx`, `.slidesx` or `.tmpltx`. It is the same document as the
plain `.paper`, `.slides` or `.tmplt`, compressed with `xz` inside a `tar`
archive, and it contains everything: the text (`document.mdx`), a
`manifest.json` and a `mimetype` file that say what it is, and every
picture under `media/`. When you move it, share it or back it up, the pictures
are included.

- **New**: New document, New presentation and New template in LosOS Cloud
  make a packed file, `Untitled document.paperx` and so on. The box packs
  the starting text, and every picture added later goes inside the file.
- **Importing** a PowerPoint, Word or OpenDocument file from LosOS Cloud
  makes a packed file. Nothing else is written next to it, so two imports
  that both have an `image1.png` do not overwrite each other's pictures.
- **Opening** a packed file works as for a plain one: the editor, Present and
  the PDF button are the same, and people editing together type together.
- **Converting**: in a plain document's page menu, **Save a packed copy**
  makes a packed file beside it and copies in the pictures it uses from the
  same folder. The original stays as it is. On the box,
  `losos-office --pack Trip.paper` does the same and
  `losos-office --unpack Trip.paperx` turns a packed file back into a plain
  one with its pictures beside it. Neither overwrites a file.
- **Safety**: a packed file is opened only if it holds nothing but those
  members, as plain files, with safe names, and stays under the size limits
  (64 MiB packed, 160 MiB unpacked, 32 MiB a picture). Anything else is
  refused whole.

Diagrams are packed the same way, as `.canvasx`: see [Diagrams](../in-depth/diagrams#files).

The plain formats keep working; nothing is converted unless you ask.

## What stays private

The editor runs on the box and reads the document straight from the box's
disk. Nothing is sent to anyone else: no update checks, no spelling or
translation services, no fonts from the internet.

Opening a document goes through LosOS Login, so only people who may open the
document themselves get into it.

## A folder of documents

`losos.office.folder` names a folder on the box whose documents LosOS
Office edits on its own, instead of LosOS Cloud's. **Documents** then appears in
the sidebar, after **Store**, for everyone who signs in. It lists the
documents in the folder and in the folders inside it, and opens each one in
the editor. Like the rest of the admin pages it answers on the box's own
network only. It is meant for a box that keeps one folder of documents for
the people on its network. Leave it empty otherwise.
