use alloc::{format, string::String, vec::Vec};

use super::Written;
use crate::Kind;

/// The last step of a job that has a matrix, an earlier step and a need.
fn step(text: &str) -> Written {
    let text = format!(
        "on: push
env:
  TOP: 1
jobs:
  make:
    outputs:
      version: x
    steps: []
  build:
    needs: [make]
    env:
      LOW: 2
    strategy:
      matrix:
        os: [a, b]
        include:
          - os: a
            fast: true
    steps:
      - id: site
        uses: losos/nix-build@v1
      - {text}"
    );
    Written::new(Kind::Workflow, &text)
}

fn names(text: &str) -> Vec<String> {
    step(text).names()
}

#[test]
fn an_expression_starts_with_a_context_or_a_function() {
    let start = step("run: echo ${{ gi| }}");
    assert!(start.has("github") && start.has("steps") && start.has("hashFiles"));
    assert_eq!(start.writes("contains").as_deref(), Some("contains(${1})"));
    assert_eq!(start.writes("always").as_deref(), Some("always()"));
    assert_eq!(start.replaced().as_deref(), Some("gi"));
}

#[test]
fn contexts_offer_what_the_file_gives_them() {
    assert_eq!(names("run: ${{ matrix.| }}"), ["os", "fast"]);
    assert_eq!(names("run: ${{ needs.| }}"), ["make"]);
    assert_eq!(names("run: ${{ needs.make.| }}"), ["result", "outputs"]);
    assert_eq!(names("run: ${{ needs.make.outputs.| }}"), ["version"]);
    assert_eq!(names("run: ${{ steps.| }}"), ["site"]);
    assert_eq!(
        names("run: ${{ steps.site.outputs.| }}"),
        ["path", "artifact-name"]
    );
    assert_eq!(names("run: ${{ env.| }}"), ["TOP", "LOW"]);
    assert!(step("run: ${{ github.| }}").has("ref_name"));
}

#[test]
fn a_condition_and_a_script_have_expressions_too() {
    assert!(step("if: git|").has("github"));
    assert!(step("if: always() && step|").has("steps"));
    assert!(step("run: |\n          echo ${{ run").text.contains("${{"));
    let script = "run: >\n          echo\n          ls ${{ runner.| }}\n";
    assert!(step(script).has("os"));
    assert_eq!(names("run: echo git|"), Vec::<String>::new());
    assert_eq!(names("if: github.ref == 'gi|'"), Vec::<String>::new());
}

#[test]
fn a_name_in_an_expression_says_what_it_is() {
    let about = |text: &str| step(text).hover().and_then(|(_, about)| about);
    assert_eq!(
        about("run: ${{ git|hub.sha }}").as_deref(),
        Some("yamlHelp.workflow.contexts.github")
    );
    assert_eq!(
        about("run: ${{ github.s|ha }}").as_deref(),
        Some("yamlHelp.workflow.GitHub.sha")
    );
    assert_eq!(
        about("if: alw|ays()").as_deref(),
        Some("yamlHelp.workflow.functions.always")
    );
}

#[test]
fn a_broken_expression_is_marked() {
    let flaws = |text: &str| step(text).flaws();
    assert_eq!(flaws("run: ${{ github.sha }}"), []);
    assert_eq!(
        flaws("run: ${{ fromJSON(needs.make.outputs.version) }}"),
        []
    );
    assert_eq!(flaws("if: github.ref == 'x' &&\n          success()"), []);
    let [(marked, says)] = &flaws("run: a ${{ github. }} b")[..] else {
        panic!("one flaw");
    };
    assert_eq!(
        (marked.as_str(), says.as_str()),
        (" github. ", "expression")
    );
    assert_eq!(flaws("if: sucess()")[0].1, "function sucess()");
}
