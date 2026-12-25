# nixos-test-vms config for the two-step Office import (Stage 0).
#
# No Collabora, LibreOffice or WOPI is on the box. The cloud's prepare route
# opens the source package in Rust, selects the structured parts and sends one
# consolidated HTML document; the create route accepts the MDX the browser
# made and writes the media and the native file. This check drives the two
# routes over the cloud socket with the small fixture packages in
# nix/tests/fixtures/office-import/, and asserts that a failed create leaves
# no native file behind. The browser conversion itself is checked by
# admin-ui/app/tests/office-import.browser.ts in `test:browser`.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  fixtures = ../../nix/tests/fixtures/office-import;
in

pkgs.testers.nixosTest {
  name = "losos-office-import";

  nodes.mattbox = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/mdns.nix
      ../../modules/containers.nix
      ../../modules/tls.nix
      ../../modules/daemon.nix
      ../../modules/identity.nix
      ../../modules/cloud.nix
    ];
    networking.hostName = "mattbox";
    losos = {
      hostName = "mattbox";
      backend.package = lososPkgs.losos-ctl;
      admin.ui = lososPkgs.losos-admin-ui;
      cloud.enable = true;
    };
    environment.systemPackages = [
      pkgs.curl
      pkgs.jq
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      diskSize = 3072;
    };
  };

  testScript = ''
    import json
    import shlex

    SOCK = "--unix-socket /run/losos-cloud/http.sock"
    DAV = "http://box/remote.php/dav/files/matus"
    ORIGIN = "-H 'Origin: https://mattbox.local' -H 'Content-Type: application/json'"

    def cloud(user, args):
        return mattbox.succeed(
            f"curl -sf {SOCK} -H 'X-Losos-Cloud-User: {user}' "
            f"-H 'X-Losos-Cloud-Name: {user.title()}' -H 'Host: mattbox.local' {args}"
        )

    def status(user, args):
        return mattbox.succeed(
            f"curl -s -o /dev/null -w '%{{http_code}}' {SOCK} "
            f"-H 'X-Losos-Cloud-User: {user}' -H 'Host: mattbox.local' {args}"
        ).strip()

    ${builtins.readFile ./graph/ask.py}
    ${builtins.readFile ./graph/files.py}
    files = Files(lambda args: cloud("matus", args), "http://box/cloud/api/graphql")
    PREPARE = """mutation($input: OfficeFileInput!) {
      officeImportPrepare(input: $input) { html name target } }"""

    def prepare(fid):
        return files.ask(PREPARE, args="-H 'Origin: https://mattbox.local'", input={"fileId": str(fid)})

    mattbox.start()
    mattbox.wait_for_unit("losos-cloud.service")
    mattbox.wait_for_unit("nginx.service")
    # The import routes live in the cloud service, not in a Collabora pod.
    mattbox.fail("systemctl cat coolwsd.service")

    with subtest("prepare consolidates a DOCX without creating a native file"):
        cloud("matus", f"-T ${fixtures}/Trip.docx '{DAV}/Trip.docx'")
        fid = files.id("Trip.docx")
        prepared = prepare(fid)
        html = prepared["html"]
        assert prepared["name"] == "Trip.docx" and prepared["target"] == "paper", prepared
        assert '<section id="office"' in html, html
        assert 'data-losos-part="word/document.xml"' in html, html
        assert 'data-losos-media="word/media/tent.png"' in html, html
        assert '<w-t>Trip plan</w-t>' in html, html
        assert 'data-losos-change' not in html, html
        assert "Trip.paper" not in files.names()

    with subtest("create writes the media and the native document after validation"):
        create = json.dumps({
            "fileId": str(fid),
            "body": "# Trip plan\n\n**bold**\n\n<Figure src=\"tent.png\" />\n",
            "media": {"tent.png": "aGVsbG8="},
        })
        created = json.loads(cloud(
            "matus", f"{ORIGIN} -d '{create}' http://box/cloud/api/office/import/create"
        ))
        assert created["name"] == "Trip.paper" and created["kind"] == "paper", created
        assert cloud("matus", f"'{DAV}/tent.png'") == "hello"
        native = cloud("matus", f"'{DAV}/Trip.paper'")
        assert "# Trip plan" in native and "**bold**" in native, native

    with subtest("a PPTX keeps all slides in presentation order"):
        cloud("matus", f"-T ${fixtures}/Trip.pptx '{DAV}/Trip.pptx'")
        fid = files.id("Trip.pptx")
        html = prepare(fid)["html"]
        slides = [
            html.index('data-losos-part="ppt/slides/slide3.xml"'),
            html.index('data-losos-part="ppt/slides/slide1.xml"'),
            html.index('data-losos-part="ppt/slides/slide2.xml"'),
        ]
        assert slides == sorted(slides), slides

    with subtest("an XLSX keeps workbook sheet order and shared strings"):
        cloud("matus", f"-T ${fixtures}/Trip.xlsx '{DAV}/Trip.xlsx'")
        fid = files.id("Trip.xlsx")
        html = prepare(fid)["html"]
        assert html.index('data-losos-sheet="Budget"') < html.index('data-losos-sheet="Trip"'), html
        assert 'data-losos-part="xl/sharedStrings.xml"' in html, html

    with subtest("a bad create fails and leaves no native document"):
        cloud("matus", f"-T ${fixtures}/Trip.docx '{DAV}/Bad.docx'")
        fid = files.id("Bad.docx")
        bad = json.dumps({"fileId": str(fid), "body": "", "media": {}})
        assert status(
            "matus", f"{ORIGIN} -d '{bad}' http://box/cloud/api/office/import/create"
        ) == "400"
        assert "Bad.paper" not in files.names()
  '';
}
