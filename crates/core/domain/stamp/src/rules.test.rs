use super::*;
use crate::Error;

#[test]
fn test_conditions_are_words_with_an_optional_glob() {
    assert_eq!("on-tag".parse::<Condition>(), Ok(Condition::OnTag));
    assert_eq!("off-tag".parse::<Condition>(), Ok(Condition::OffTag));
    assert_eq!("dirty".parse::<Condition>(), Ok(Condition::Dirty));
    assert_eq!("clean".parse::<Condition>(), Ok(Condition::Clean));
    assert_eq!(
        "branch:release/*".parse::<Condition>(),
        Ok(Condition::Branch("release/*".to_string()))
    );
    assert_eq!(
        "not-branch:main".parse::<Condition>(),
        Ok(Condition::NotBranch("main".to_string()))
    );
}

#[test]
fn test_other_words_are_not_conditions() {
    for text in [
        "",
        "tag",
        "On-Tag",
        "branch:",
        "not-branch:",
        "branch",
        "dirty:x",
        "main",
    ] {
        assert_eq!(
            text.parse::<Condition>(),
            Err(Error::InvalidCondition {
                condition: text.to_string()
            }),
            "{text:?}"
        );
    }
}

#[test]
fn test_a_condition_is_judged_by_the_state() {
    let state = |on_tag, dirty, branch: Option<&str>| crate::RepoState {
        on_tag,
        dirty,
        commits_since: 0,
        hash: "abc".to_string(),
        branch: branch.map(str::to_string),
        datetime: crate::UtcDateTime::new(2026, 1, 1, 0, 0, 0).unwrap(),
        latest_tag: None,
        latest_version: None,
    };
    let release = state(true, false, Some("main"));
    assert!(Condition::OnTag.holds(&release));
    assert!(!Condition::OffTag.holds(&release));
    assert!(Condition::Clean.holds(&release));
    assert!(!Condition::Dirty.holds(&release));
    let dirty = state(false, true, Some("feature/x"));
    assert!(Condition::OffTag.holds(&dirty) && Condition::Dirty.holds(&dirty));
    assert!(!Condition::OnTag.holds(&dirty) && !Condition::Clean.holds(&dirty));
    assert!(Condition::Branch("feature/*".to_string()).holds(&dirty));
    assert!(!Condition::Branch("main".to_string()).holds(&dirty));
    assert!(Condition::NotBranch("main".to_string()).holds(&dirty));
    assert!(!Condition::NotBranch("feature/*".to_string()).holds(&dirty));
    let detached = state(false, false, None);
    assert!(
        !Condition::Branch("*".to_string()).holds(&detached),
        "no branch matches no glob"
    );
    assert!(
        Condition::NotBranch("*".to_string()).holds(&detached),
        "and is not on any branch"
    );
}

#[test]
fn test_a_rule_holds_when_every_condition_does() {
    let rule = Rule::new(
        vec![Condition::OffTag, Condition::Dirty],
        Target::Prerelease,
        "x",
    );
    let state = |on_tag, dirty| crate::RepoState {
        on_tag,
        dirty,
        commits_since: 0,
        hash: String::new(),
        branch: None,
        datetime: crate::UtcDateTime::new(2026, 1, 1, 0, 0, 0).unwrap(),
        latest_tag: None,
        latest_version: None,
    };
    assert!(rule.holds(&state(false, true)));
    assert!(!rule.holds(&state(false, false)));
    assert!(!rule.holds(&state(true, true)));
    assert!(
        Rule::new(vec![], Target::Metadata, "x").holds(&state(true, false)),
        "no condition always holds"
    );
}

#[test]
fn test_the_placeholders_of_a_value_are_checked() {
    assert_eq!(
        Rule::new(vec![], Target::Prerelease, "g{short_hash}").validate(3),
        Ok(())
    );
    assert_eq!(
        Rule::new(vec![], Target::Prerelease, "{nope}").validate(3),
        Err(Error::UnknownPlaceholder {
            rule: 3,
            name: "nope".to_string()
        })
    );
    assert_eq!(
        Rule::new(vec![], Target::Prerelease, "open{short_hash").validate(0),
        Err(Error::UnterminatedPlaceholder { rule: 0 })
    );
    assert_eq!(
        Rule::new(vec![], Target::Metadata, "dirty").validate(0),
        Ok(())
    );
    for name in [
        "hash",
        "short_hash",
        "medium_hash",
        "datetime",
        "commits_since",
        "branch",
        "latest_tag",
    ] {
        assert_eq!(
            Rule::new(vec![], Target::Metadata, format!("{{{name}}}")).validate(0),
            Ok(()),
            "{name}"
        );
    }
}

#[test]
fn test_the_default_template_ships_the_three_metadata_rules_and_no_dirty_word() {
    let template = Template::default();
    assert_eq!(template.rules().len(), 3);
    assert_eq!(template.validate(), Ok(()));
    assert!(
        template
            .rules()
            .iter()
            .all(|rule| rule.target() == Target::Metadata),
        "identity, never ordering"
    );
    let values: Vec<&str> = template.rules().iter().map(Rule::value).collect();
    assert_eq!(values, ["g{short_hash}", "g{short_hash}", "{datetime}"]);
    assert_eq!(template.rules()[0].when(), [Condition::OffTag]);
    assert_eq!(
        template.rules()[1].when(),
        [Condition::OnTag, Condition::Dirty]
    );
    assert_eq!(template.rules()[2].when(), [Condition::Dirty]);
}

#[test]
fn test_a_template_may_drop_every_rule() {
    let mut rules = Template::default().rules().to_vec();
    rules.retain(|rule| rule.target() != Target::Metadata);
    let template = Template::from_rules(rules).unwrap();
    assert!(template.rules().is_empty());
}

#[test]
fn test_from_rules_validates_each_rule_with_its_index() {
    let rules = vec![
        Rule::new(vec![], Target::Prerelease, "ok"),
        Rule::new(vec![], Target::Prerelease, "{bad}"),
    ];
    assert_eq!(
        Template::from_rules(rules),
        Err(Error::UnknownPlaceholder {
            rule: 1,
            name: "bad".to_string()
        })
    );
}

#[test]
fn test_every_placeholder_of_a_value_is_checked_not_only_the_first() {
    assert_eq!(
        Rule::new(vec![], Target::Prerelease, "{hash}.{short_hash}x{datetime}").validate(0),
        Ok(())
    );
    assert_eq!(
        Rule::new(vec![], Target::Prerelease, "{hash}{nope}").validate(2),
        Err(Error::UnknownPlaceholder {
            rule: 2,
            name: "nope".to_string()
        })
    );
    assert_eq!(
        Rule::new(vec![], Target::Prerelease, "{hash}.{short_hash}.{x").validate(1),
        Err(Error::UnterminatedPlaceholder { rule: 1 })
    );
}

#[test]
fn test_a_condition_is_written_as_the_word_it_is_read_from() {
    for word in [
        "on-tag",
        "off-tag",
        "dirty",
        "clean",
        "branch:feature/*",
        "not-branch:main",
    ] {
        let condition: Condition = word.parse().unwrap();
        assert_eq!(condition.to_string(), word);
    }
}
