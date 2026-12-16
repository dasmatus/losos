# The admin UI for a VM test that never opens Diagrams.
#
# The SPA imports the Diagrams screen lazily, so `tsc` and the bundler still
# resolve its WebAssembly core (src/lab/core-pkg), a Rust build the test
# does not need. A stand-in with the same module name takes its place;
# every page and the normal `bun run build` stay.
# The stand-in's init throws, so a page that did open Diagrams would show
# its error rather than half a canvas.
#
#   withoutLab = import ./admin-ui-without-lab.nix;
#   ui = withoutLab lososPkgs.losos-admin-ui;
#   before = withoutLab (lososPkgs.losos-admin-ui.overrideAttrs { src = /path/to/main/admin-ui/app; });
ui:
ui.overrideAttrs (_: {
  pname = "losos-admin-ui-without-lab";
  preBuild = ''
    stub() {
      mkdir -p "$(dirname "$1")"
      cat > "$1.js" <<'JS'
    export default async function init() { throw new Error("no Diagrams in this build"); }
    export class DiagramCore {}
    JS
      cat > "$1.d.ts" <<'TS'
    export default function init(...args: any[]): Promise<any>;
    export class DiagramCore { constructor(...args: any[]); [k: string]: any }
    TS
      : > "$1_bg.wasm"
    }
    stub src/lab/core-pkg/losos_lab_core
  '';
})
