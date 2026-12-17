//! Numbered figures, tables and listings: the numbers, the captions'
//! labels in each language, references by id and the lists of them.

use losos_mdx::{render, Flavour, Plain};

fn html(source: &str) -> (String, Vec<String>) {
    let r = render(source, Flavour::Mdx, &Plain).expect("reads");
    let problems = r.problems.into_iter().map(|p| p.message).collect();
    (r.html, problems)
}

#[test]
fn pictures_with_captions_are_numbered_in_order() {
    let (out, problems) = html(
        "<Figure src=\"a.png\" caption=\"First\" />\n\n\
         <Figure src=\"b.png\" />\n\n\
         <Figure src=\"c.png\" caption=\"Third\" />\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert!(out.contains("<span class=\"mdx-caption-label\">Figure 1:</span> First"));
    assert!(out.contains("<span class=\"mdx-caption-label\">Figure 2:</span> Third"));
    // A picture with no caption takes no number.
    assert_eq!(out.matches("mdx-caption-label").count(), 2);
    assert!(out.contains("id=\"figure-1\""));
}

#[test]
fn a_figure_around_a_table_or_code_is_numbered_as_one() {
    let (out, problems) = html(
        "<Figure caption=\"Ports\">\n\n| Port | Service |\n|---|---|\n| 80 | nginx |\n\n</Figure>\n\n\
         <Figure caption=\"Setup\">\n\n```nix\n{ }\n```\n\n</Figure>\n\n\
         <Table caption=\"Second\"><Row><Cell>x</Cell></Row></Table>\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert!(out.contains("mdx-figure-table"));
    assert!(out.contains("Table 1:</span> Ports</figcaption><table>"));
    assert!(out.contains("Listing 1:</span> Setup</figcaption><pre>"));
    assert!(out.contains("<caption><span class=\"mdx-caption-label\">Table 2:</span> Second"));
}

#[test]
fn kind_names_what_a_figure_is() {
    let (out, _) = html("<Figure caption=\"Shell\" kind=\"listing\">\n\nplain text\n\n</Figure>\n");
    assert!(out.contains("Listing 1:</span> Shell"));
}

#[test]
fn captions_follow_the_documents_language() {
    let doc = "<Figure src=\"a.png\" caption=\"x\" />\n\n<Table caption=\"y\"><Row><Cell>z</Cell></Row></Table>\n";
    let (sk, _) = html(&format!("---\nlang: sk\n---\n{doc}"));
    assert!(sk.contains("Obr. 1:") && sk.contains("Tabuľka 1:"), "{sk}");
    let (de, _) = html(&format!("---\nlang: de\n---\n{doc}"));
    assert!(
        de.contains("Abbildung 1:") && de.contains("Tabelle 1:"),
        "{de}"
    );
}

#[test]
fn a_reference_names_the_number_before_or_after_it() {
    let (out, problems) = html(
        "See <Ref to=\"arch\" />.\n\n\
         <Figure src=\"a.png\" caption=\"Architecture\" id=\"arch\" />\n\n\
         And <Ref to=\"arch\" /> again.\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(out.matches("href=\"#arch\"").count(), 2);
    assert!(out.contains("class=\"mdx-ref\""));
    assert!(out.contains(">Figure 1</a>"));
    assert!(out.contains("id=\"arch\""));
}

#[test]
fn a_reference_to_nothing_is_a_problem() {
    let (out, problems) = html("See <Ref to=\"gone\" />.\n");
    assert_eq!(
        problems,
        vec!["no figure, table or listing has the id gone".to_string()]
    );
    assert!(out.contains("mdx-ref is-missing"));
}

#[test]
fn an_id_used_twice_keeps_the_first() {
    let (out, problems) = html(
        "<Figure src=\"a.png\" caption=\"A\" id=\"x\" />\n\n<Figure src=\"b.png\" caption=\"B\" id=\"x\" />\n",
    );
    assert_eq!(problems, vec!["the id x is already used".to_string()]);
    assert!(out.contains("id=\"x\"") && out.contains("id=\"figure-2\""));
}

#[test]
fn a_list_of_figures_links_each_one() {
    let (out, problems) = html(
        "<ListOfFigures title=\"Figures\" />\n\n<ListOfFigures kind=\"table\" />\n\n\
         <Figure src=\"a.png\" caption=\"One\" />\n\n<Chart src=\"s.sheet\" title=\"Two\" id=\"c\" />\n\n\
         <Table caption=\"T\"><Row><Cell>x</Cell></Row></Table>\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert!(out.contains("<p class=\"mdx-lof-title\">Figures</p>"));
    assert!(out.contains("<a href=\"#figure-1\" rel=\"noopener noreferrer\"><span class=\"mdx-caption-label\">Figure 1:</span> One</a>"));
    assert!(out.contains("<a href=\"#c\" rel=\"noopener noreferrer\"><span class=\"mdx-caption-label\">Figure 2:</span> Two</a>"));
    assert!(out.contains("data-kind=\"table\""));
    assert!(out.contains("Table 1:</span> T</a>"));
}

#[test]
fn a_figure_with_neither_picture_nor_body_is_a_problem() {
    let (_, problems) = html("<Figure caption=\"Nothing\" />\n");
    assert_eq!(
        problems,
        vec!["<Figure> needs a src or something inside it".to_string()]
    );
}

#[test]
fn a_caption_cannot_carry_markup() {
    let (out, _) = html("<Figure src=\"a.png\" caption=\"<script>x</script>\" />\n");
    assert!(!out.contains("<script>"));
    assert!(out.contains("&lt;script&gt;"));
}

#[test]
fn a_chart_with_data_is_drawn_as_svg() {
    let (out, problems) =
        html("<Chart type=\"bar\" data=\"Jan: 4; Feb: 8\" series=\"Sales\" title=\"Sales\" />\n");
    assert!(problems.is_empty(), "{problems:?}");
    assert!(out.contains("<svg class=\"mdx-chart-plot\" viewBox=\"0 0 320 180\" role=\"img\" aria-label=\"Sales\">"), "{out}");
    assert_eq!(
        out.matches("<rect class=\"mdx-chart-bar mdx-chart-s1\"")
            .count(),
        2
    );
    assert!(out.contains("<title>Feb: 8</title>"));
    assert!(out.contains("<li class=\"mdx-chart-s1\">Sales</li>"));
    assert!(out.contains("<span class=\"mdx-caption-label\">Figure 1:</span> Sales"));
}

#[test]
fn lines_and_pies_are_drawn_from_the_same_data() {
    let (line, _) = html("<Chart type=\"line\" data=\"A: 1; B: 3\" />\n");
    assert!(
        line.contains("class=\"mdx-chart-line mdx-chart-s1\" d=\"M "),
        "{line}"
    );
    assert!(line.contains("pathLength=\"1\""));
    let (pie, _) = html("<Chart type=\"donut\" data=\"A: 1; B: 3\" />\n");
    assert!(pie.contains("stroke-dasharray=\"25 100\""), "{pie}");
    assert!(pie.contains("stroke-dasharray=\"75 100\" stroke-dashoffset=\"-25\""));
    assert!(pie.contains("transform=\"rotate(-90 160 90)\""));
}

#[test]
fn bad_chart_data_is_a_problem_and_draws_nothing() {
    let (out, problems) = html("<Chart data=\"Jan four\" />\n");
    assert!(
        problems.iter().any(|p| p.contains("needs a label")),
        "{problems:?}"
    );
    assert!(!out.contains("<svg"));
    let (_, problems) = html("<Chart type=\"bar\" />\n");
    assert!(problems.iter().any(|p| p.contains("needs data or a src")));
}

#[test]
fn raw_svg_keeps_only_numbers_and_geometry() {
    let out = render(
        "<svg viewBox=\"0 0 1 1\" onload=\"x()\"><path d=\"M 0 0 L url(#a)\" /><circle transform=\"matrix(9)\" fill=\"red\" r=\"1\" /><use href=\"#a\" /></svg>\n",
        Flavour::Md,
        &Plain,
    )
    .expect("reads")
    .html;
    assert!(out.contains("<svg viewBox=\"0 0 1 1\">"), "{out}");
    assert!(
        !out.contains("onload") && !out.contains("url(") && !out.contains("matrix"),
        "{out}"
    );
    assert!(!out.contains("red") && !out.contains("<use"), "{out}");
}
