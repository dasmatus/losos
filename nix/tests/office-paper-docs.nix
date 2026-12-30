# The documents nix/tests/office-paper.nix uploads to the box's LosOS
# Cloud before Chromium opens them.
{ pkgs }:

{
  # Footnotes test document, shared with nix/tests/office-pdf.nix.
  sources = import ./office-sources.nix { inherit pkgs; };

  # A document with script in every place MDX and HTML could carry it.
  hostile = pkgs.writeText "Hostile.paper" ''
    # Hello

    <script>window.__ran = 1</script>

    <img src="x" onerror="window.__ran = 2" />

    {window.__ran = 3}

    <Callout type="note" onClick="window.__ran = 4">Boo</Callout>

    <a href="javascript:window.__ran = 5">click</a>

    export const x = (window.__ran = 6)
  '';

  # Numbered figures, a table caption, cross-references, a list of
  # tables and GitHub's Markdown, in a Slovak document.
  figures = pkgs.writeText "Figures.paper" ''
    ---
    lang: sk
    ---

    # Záhrada

    Na <Ref to="bed" /> je záhon, <Ref to="crops" /> uvádza plodiny a <Ref to="water" /> polievanie.

    <Figure src="bed.png" alt="Paradajka" caption="Záhon s paradajkami" id="bed" />

    <Figure caption="Čo kde rastie" id="crops">

    | Záhon | Plodina | Kedy |
    | :--- | :--- | ---: |
    | 1 | Paradajky | máj |
    | 2 | Fazuľa | jún |

    </Figure>

    <Figure caption="Polievanie" id="water">

    ```sh
    losos-ctl status
    ```

    </Figure>

    - [x] ~~kúpiť semená~~
    - [ ] zasadiť, pozri https://losos.dasmat.us[^1]

    <ListOfFigures kind="table" title="Zoznam tabuliek" />

    [^1]: Príručka LosOS.
  '';

  # A document in the built-in STN 01 6910 look: the blocks before the
  # first page break are its title page, the chapters are numbered.
  report = pkgs.writeText "Report.paper" ''
    ---
    template: stn-01-6910
    headings:
      numbered: true
    ---

    # Garden report

    Allotment association

    Bratislava, 2026

    <PageBreak />

    <TableOfContents />

    ## The beds

    Each bed was dug twice and planted in May. The tomatoes did best by the south fence.[^1]

    ## The water

    One barrel per bed was enough for the whole summer.

    [^1]: Measured in kilograms of fruit per bed.
  '';

  # A template of the owner's own: a look and a title page to fill in.
  letterhead = pkgs.writeText "Letterhead.tmplt" ''
    ---
    page:
      margins: { top: 30mm, right: 20mm, bottom: 25mm, left: 30mm }
      font: DejaVu Serif
      fontSize: 11pt
      lineSpacing: 1.5
      align: justify
      numbers: bottom-right
      titlePage: true
    headings:
      numbered: true
    lang: en
    ---

    # Title of the report

    Author

    <PageBreak />

    ## Introduction

    Write here.
  '';

  # A template with no front matter: a title page of blanks to fill in.
  cover = pkgs.writeText "Cover.tmplt" ''
    [Názov spolku]

    [Oddelenie] · [Skupina]

    # [Téma]

    Výročná správa

    Vypracoval: [Meno autora]

    Schválil: [Meno predsedu]

    [Rok]

    <PageBreak />

    ## [Názov prvej kapitoly]

    [Text prvej kapitoly]
  '';
}
