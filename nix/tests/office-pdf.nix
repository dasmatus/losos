# nixos-test-vms config for LosOS Office's PDFs (backend/src/cloud/pdf/,
# modules/office-pdf.nix): a Slovak document of two A5 pages with a table
# of contents and three citations of two sources goes through
# GET /cloud/api/office/pdf/{id}, and pdftotext reads each page:
#
#   * the table of contents names each heading's page;
#   * each note is at the foot of the page that cites it, under the number
#     of its citation, and the source cited again on page two is there again;
#   * POST sends the page's text, which wins over the file;
#   * the maker is WeasyPrint behind its own socket, with no network.
#
# The pages are drawn to PNG in $out/pdf for the pull request's pictures.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };

  document = pkgs.writeText "Zdroje.paper" ''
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
  '';
in

pkgs.testers.nixosTest {
  name = "losos-office-pdf";

  nodes.mattbox = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/mdns.nix
      ../../modules/containers.nix
      ../../modules/tls.nix
      ../../modules/daemon.nix
      ../../modules/identity.nix
      ../../modules/cloud.nix
      ../../modules/office-pdf.nix
    ];
    networking.hostName = "mattbox";
    losos = {
      hostName = "mattbox";
      backend.package = lososPkgs.losos-ctl;
      admin.ui = lososPkgs.losos-admin-ui;
      cloud.enable = true;
      forgejo.enable = false;
    };
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
      pkgs.poppler-utils
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      diskSize = 3072;
    };
  };

  testScript = ''
    import json
    import re

    SOCK = "--unix-socket /run/losos-cloud/http.sock"
    WHO = "-H 'X-Losos-Cloud-User: matus' -H 'Host: mattbox.local'"
    API = "http://box/cloud/api"

    def cloud(args):
        return mattbox.succeed(f"curl -sf {SOCK} {WHO} {args}")

    def page(n, pdf="/tmp/zdroje.pdf"):
        return mattbox.succeed(f"pdftotext -layout -f {n} -l {n} {pdf} -")

    mattbox.start()
    mattbox.wait_for_unit("losos-cloud.service")
    mattbox.wait_for_unit("losos-office-pdf.socket")

    with subtest("the maker has its own socket, no network and none of the box's files"):
        unit = mattbox.succeed("systemctl cat 'losos-office-pdf@.service'")
        for want in ["PrivateNetwork=true", "TemporaryFileSystem=/var/lib:ro", "RuntimeMaxSec=110s", "weasyprint"]:
            assert want in unit, f"{want} not in {unit}"
        mattbox.succeed("stat -c '%U %a' /run/losos-office-pdf/pdf.sock | grep -qx 'losos-cloud 600'")

    with subtest("the document becomes a PDF of two pages"):
        cloud("-T ${document} http://box/remote.php/dav/files/matus/Zdroje.paper")
        listing = json.loads(cloud(f"'{API}/files?path='"))
        fid = next(e["id"] for e in listing["entries"] if e["name"] == "Zdroje.paper")
        head = cloud(f"-D - -o /tmp/zdroje.pdf {API}/office/pdf/{fid}")
        assert "application/pdf" in head, head
        assert "filename*=UTF-8'''Zdroje.pdf" in head, head
        info = mattbox.succeed("pdfinfo /tmp/zdroje.pdf")
        assert re.search(r"^Pages:\s+2$", info, re.M), info
        assert "Záhrada na balkóne" in info, info

    with subtest("the table of contents names each heading's page"):
        one = page(1)
        assert re.search(r"Úvod[ .]*1\s*$", one, re.M), one
        assert re.search(r"Metódy[ .]*2\s*$", one, re.M), one

    with subtest("each note is at the foot of the page that cites it"):
        one, two = page(1), page(2)
        # Page one: citation 1 and its note, after the text.
        assert "Novák, J. Záhrada na balkóne" in one, one
        assert "Kováč" not in one, one
        assert one.index("slnka") < one.index("Novák"), one
        assert re.search(r"^\s*1\s+Novák, J\.", one, re.M), one
        # Page two: citations 2 and 3, the book again under its new number.
        assert re.search(r"^\s*2\s+Kováč, M\. Pôda a voda", two, re.M), two
        assert re.search(r"^\s*3\s+Novák, J\. Záhrada na balkóne", two, re.M), two
        assert two.index("knihe") < two.index("Kováč"), two

    with subtest("the page's text wins over the file"):
        mattbox.succeed(
            "printf '# Iný\\n\\nText.[^a]\\n\\n[^a]: Iný zdroj.\\n' > /tmp/text.paper"
        )
        cloud(
            "-H 'Origin: https://mattbox.local' -H 'Content-Type: text/plain'"
            f" --data-binary @/tmp/text.paper -o /tmp/text.pdf {API}/office/pdf/{fid}"
        )
        text = mattbox.succeed("pdftotext /tmp/text.pdf -")
        assert "Iný zdroj." in text and "Novák" not in text, text

    with subtest("the pages as pictures"):
        mattbox.succeed("mkdir -p /tmp/pdf && pdftoppm -r 110 -png /tmp/zdroje.pdf /tmp/pdf/page")
        mattbox.copy_from_vm("/tmp/pdf", "")
  '';
}
