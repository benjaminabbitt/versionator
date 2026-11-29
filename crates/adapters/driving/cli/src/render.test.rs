use versionator_stamp::{Parts, Stamp};
use versionator_version::Version;

use super::*;

fn stamp() -> Stamp {
    Stamp {
        prefix: "v".to_string(),
        version: Version::parse("1.2.4-dev.3+gabc1234").unwrap(),
        parts: Parts {
            core: "1.2.3".to_string(),
            prerelease: String::new(),
            on_tag: false,
            dirty: true,
            hash: "abc".to_string(),
            latest_tag: Some("v1.2.3".to_string()),
            latest_version: Some("1.2.3".to_string()),
            commits_since: 3,
        },
        warnings: vec![],
    }
}

#[test]
fn test_the_version_answer_is_the_stamp_and_its_parts() {
    let json = serde_json::to_value(VersionAnswer::of(&stamp(), None)).unwrap();
    assert_eq!(json["stamp"], "v1.2.4-dev.3+gabc1234");
    assert_eq!(json["parts"]["core"], "1.2.3");
    assert_eq!(json["parts"]["on_tag"], false);
    assert_eq!(json["parts"]["dirty"], true);
    assert_eq!(json["parts"]["latest_tag"], "v1.2.3");
    assert_eq!(json["parts"]["latest_version"], "1.2.3");
    assert_eq!(json["parts"]["commits_since"], 3);
    assert!(json.get("rendered").is_none());
}

#[test]
fn test_a_rendered_template_is_in_the_answer_when_there_is_one() {
    let json = serde_json::to_value(VersionAnswer::of(&stamp(), Some("x".to_string()))).unwrap();
    assert_eq!(json["rendered"], "x");
}

#[test]
fn test_a_text_answer_names_the_provider_only_when_it_has_one() {
    let with = TextAnswer {
        provider: Some("shell"),
        text: "t".to_string(),
        written: None,
    };
    assert_eq!(serde_json::to_value(with).unwrap()["provider"], "shell");
    let without = TextAnswer {
        provider: None,
        text: "t".to_string(),
        written: Some("/p".to_string()),
    };
    let json = serde_json::to_value(without).unwrap();
    assert!(json.get("provider").is_none());
    assert_eq!(json["written"], "/p");
}
