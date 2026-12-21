# A Slovak document of two A5 pages that cites two sources three times,
# the first again on page two, with a table of contents: the footnotes
# "pod čiarou" of nix/tests/office-pdf.nix and nix/tests/office-paper.nix.
{ pkgs }:

pkgs.writeText "Zdroje.paper" ''
  ---
  lang: sk
  title: Záhrada na balkóne
  page:
    size: A5
    margin: narrow
  ---

  <TableOfContents title="Obsah" />

  # Úvod

  Paradajky rastú aj na balkóne, ak majú dosť slnka.[^kniha] Stačí im
  nádoba s objemom aspoň desať litrov a pravidelné polievanie.

  <PageBreak />

  # Metódy

  Pôdu sme merali každý týždeň.[^clanok] Postup je ten istý ako v knihe.[^kniha]

  [^kniha]: Novák, J. Záhrada na balkóne. Bratislava: Príroda, 2020.

  [^clanok]: Kováč, M. Pôda a voda. Záhradník, 2021, roč. 12, č. 3.
''
