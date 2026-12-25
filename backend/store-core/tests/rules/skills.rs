//! Repositories of skills.

use losos_store_core::{CuratedSkill, Frontmatter, Shelf, SkillSource, Taken};

#[test]
fn frontmatter_names_a_skill_and_a_changed_upstream_costs_no_panic() {
    let good =
        "---\nname: architect\ndescription: \"Sketch the shape first.\"\n---\n\n# Architect\n";
    assert_eq!(
        Frontmatter::read(good),
        Some(Frontmatter::new(
            "architect".into(),
            "Sketch the shape first.".into()
        ))
    );
    assert!(Frontmatter::read("# no frontmatter").is_none());
    let tree = r#"{"tree":[{"path":"skills/architect/SKILL.md","type":"blob"},{"path":"skills/docx/SKILL.md","type":"blob"}]}"#;
    let spec = SkillSource::parse("backnotprop/pstack").unwrap();
    assert_eq!(
        spec.skill_paths(tree, &Taken::tools()),
        vec!["skills/architect/SKILL.md"]
    );
}

#[test]
fn a_custom_source_is_only_owner_repo_subpath_and_ref() {
    assert_eq!(
        SkillSource::parse("owner/repo/skills/nested#v1.2").unwrap(),
        SkillSource::build()
            .owner("owner".into())
            .repo("repo".into())
            .subpath("skills/nested".into())
            .reference("v1.2".into())
            .done()
    );
    for bad in [
        "https://evil.example/repo",
        "owner/repo/../../etc",
        "owner/repo/./etc",
        "owner/repo?x=1",
        "owner",
        "owner/repo#http://evil",
        "../repo",
    ] {
        assert!(SkillSource::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn every_repository_a_box_starts_with_can_be_asked() {
    for shelf in Shelf::default_skills() {
        assert!(
            SkillSource::parse(shelf.source()).is_ok(),
            "{}",
            shelf.source()
        );
    }
}

#[test]
fn a_name_the_box_has_taken_is_not_offered() {
    let taken = Taken::with_skills(["catchup"]);
    for name in ["Box Status", "git.search.code", "Catchup"] {
        assert!(taken.holds(name), "{name}");
    }
    assert!(!Taken::tools().holds("catchup"));
    let kept = CuratedSkill::items(&Taken::with_skills(["architect"]));
    assert_eq!(kept.len(), CuratedSkill::items(&taken).len() - 1);
    assert_eq!(
        *CuratedSkill::items(&taken)[0].install_ref(),
        "git+https://github.com/backnotprop/pstack.git#skills/architect"
    );
}

#[test]
fn addresses_carry_the_encoded_reference_and_path() {
    let source = SkillSource::parse("owner/repo#a/b").unwrap();
    let encode = |part: &str| format!("<{part}>");
    assert_eq!(
        source.tree_url(encode),
        "https://api.github.com/repos/owner/repo/git/trees/<a/b>?recursive=1"
    );
    assert_eq!(
        source.raw_url("x/SKILL.md", encode),
        "https://raw.githubusercontent.com/owner/repo/a/b/<x>/<SKILL.md>"
    );
}
