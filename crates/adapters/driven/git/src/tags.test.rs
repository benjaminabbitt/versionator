use super::*;

fn v(text: &str) -> Version {
    Version::parse(text).unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

const ANY: Names<'static> = Names {
    scope: "",
    prefix: None,
};

#[test]
fn test_a_tag_is_the_scope_the_prefix_and_a_strict_version() {
    let tools = Names {
        scope: "tools/",
        prefix: Some("v"),
    };
    assert_eq!(tools.parse("tools/v1.2.3").unwrap().version, v("1.2.3"));
    assert!(tools.parse("v1.2.3").is_none(), "the scope is missing");
    assert!(
        tools.parse("tools/1.2.3").is_none(),
        "the prefix is missing"
    );
    assert!(tools.parse("other/v1.2.3").is_none());
    assert!(tools.parse("tools/v1.2").is_none(), "not a version");
}

#[test]
fn test_without_a_configured_prefix_v_and_capital_v_and_none_are_read() {
    for tag in ["v1.2.3", "V1.2.3", "1.2.3"] {
        assert_eq!(ANY.parse(tag).unwrap().version, v("1.2.3"), "{tag}");
    }
    assert!(ANY.parse("release-1.2.3").is_none());
}

#[test]
fn test_a_configured_prefix_is_the_only_one_read() {
    let release = Names {
        scope: "",
        prefix: Some("release-"),
    };
    assert!(release.parse("release-1.2.3").is_some());
    assert!(release.parse("v1.2.3").is_none());
    let none = Names {
        scope: "",
        prefix: Some(""),
    };
    assert!(none.parse("1.2.3").is_some());
    assert!(none.parse("v1.2.3").is_none());
}

#[test]
fn test_a_root_project_does_not_read_a_scoped_tag() {
    assert!(ANY.parse("tools/v1.2.3").is_none());
}

#[test]
fn test_a_version_the_strict_grammar_rejects_is_not_a_tag() {
    for tag in ["v1.2.x", "v1.0.*", "v01.2.3", "v1.2.3.4", "vv1.2.3", "v"] {
        assert!(ANY.parse(tag).is_none(), "{tag}");
    }
}

#[test]
fn test_the_highest_semver_wins_not_the_latest_or_the_last_listed() {
    let selection = select(
        ANY,
        &v("1.0.0"),
        &names(&["v1.10.0", "v1.9.0", "v2.0.0", "v1.2.0", "junk"]),
        &[],
    );
    assert_eq!(selection.latest.unwrap().name, "v2.0.0");
    let ten = select(ANY, &v("1.0.0"), &names(&["v1.9.0", "v1.10.0"]), &[]);
    assert_eq!(ten.latest.unwrap().name, "v1.10.0");
}

#[test]
fn test_a_prerelease_tag_is_not_a_base_unless_it_is_the_declared_version() {
    let tags = names(&["v1.2.0", "v1.3.0-rc.1"]);
    let released = select(ANY, &v("1.2.0"), &tags, &[]);
    assert_eq!(released.latest.unwrap().name, "v1.2.0");
    let candidate = select(ANY, &v("1.3.0-rc.1"), &tags, &[]);
    assert_eq!(candidate.latest.unwrap().name, "v1.3.0-rc.1");
}

#[test]
fn test_no_tag_is_no_latest_and_not_on_a_tag() {
    let selection = select(ANY, &v("1.0.0"), &names(&["junk"]), &names(&["junk"]));
    assert_eq!(selection, Selection::default());
}

#[test]
fn test_head_is_on_a_tag_when_it_carries_the_declared_versions() {
    let at_head = names(&["v1.2.3"]);
    let on = select(ANY, &v("1.2.3"), &at_head, &at_head);
    assert!(on.on_tag);
    assert_eq!(on.at_head.unwrap().name, "v1.2.3");
    let off = select(ANY, &v("1.2.4"), &at_head, &at_head);
    assert!(!off.on_tag);
    assert_eq!(
        off.at_head.unwrap().name,
        "v1.2.3",
        "a tag, but not the declared version's"
    );
}

#[test]
fn test_a_prerelease_tag_at_head_counts_for_on_tag() {
    let at_head = names(&["v1.3.0-rc.1"]);
    let selection = select(ANY, &v("1.3.0-rc.1"), &at_head, &at_head);
    assert!(selection.on_tag);
    let other = select(ANY, &v("1.3.0"), &at_head, &at_head);
    assert!(!other.on_tag);
}

#[test]
fn test_build_metadata_does_not_tell_versions_apart() {
    let at_head = names(&["v1.2.3+build.5"]);
    assert!(select(ANY, &v("1.2.3"), &at_head, &at_head).on_tag);
}

#[test]
fn test_the_tag_at_head_is_the_declared_one_over_a_higher_one() {
    let at_head = names(&["v1.2.3", "v1.2.4"]);
    let selection = select(ANY, &v("1.2.3"), &at_head, &at_head);
    assert_eq!(selection.at_head.unwrap().name, "v1.2.3");
    assert!(selection.on_tag);
}

#[test]
fn test_equal_versions_are_told_apart_by_name_so_the_choice_is_stable() {
    let both = names(&["v1.2.3", "1.2.3"]);
    let selection = select(ANY, &v("1.2.3"), &both, &[]);
    assert_eq!(selection.latest.unwrap().name, "v1.2.3");
}
