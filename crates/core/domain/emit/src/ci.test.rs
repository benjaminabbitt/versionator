use std::collections::BTreeMap;

use versionator_version::Version;

use super::*;

fn vars(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn sample() -> BTreeMap<String, String> {
    vars(&[
        ("VERSION", "v2.5.3"),
        ("VERSION_MAJOR", "2"),
        ("VERSION_PRERELEASE", ""),
    ])
}

fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| {
        pairs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
    }
}

#[test]
fn test_the_provider_is_detected_from_its_environment_variable() {
    assert_eq!(
        Provider::detect(env(&[("GITHUB_ACTIONS", "true")])),
        Some(Provider::Github)
    );
    assert_eq!(
        Provider::detect(env(&[("GITLAB_CI", "true")])),
        Some(Provider::Gitlab)
    );
    assert_eq!(
        Provider::detect(env(&[("TF_BUILD", "True")])),
        Some(Provider::Azure)
    );
    assert_eq!(
        Provider::detect(env(&[("CIRCLECI", "true")])),
        Some(Provider::Circleci)
    );
    assert_eq!(
        Provider::detect(env(&[("JENKINS_URL", "http://ci")])),
        Some(Provider::Jenkins)
    );
    assert_eq!(Provider::detect(env(&[])), None);
}

#[test]
fn test_the_values_that_count_are_exact() {
    assert_eq!(Provider::detect(env(&[("GITHUB_ACTIONS", "false")])), None);
    assert_eq!(Provider::detect(env(&[("GITHUB_ACTIONS", "True")])), None);
    assert_eq!(Provider::detect(env(&[("TF_BUILD", "true")])), None);
    assert_eq!(Provider::detect(env(&[("JENKINS_URL", "")])), None);
    assert_eq!(Provider::detect(env(&[("CIRCLECI", "True")])), None);
    assert_eq!(Provider::detect(env(&[("GITLAB_CI", "1")])), None);
}

#[test]
fn test_when_several_are_set_the_first_in_this_order_wins() {
    let all = &[
        ("JENKINS_URL", "u"),
        ("CIRCLECI", "true"),
        ("TF_BUILD", "True"),
        ("GITLAB_CI", "true"),
        ("GITHUB_ACTIONS", "true"),
    ];
    assert_eq!(Provider::detect(env(all)), Some(Provider::Github));
    assert_eq!(Provider::detect(env(&all[..4])), Some(Provider::Gitlab));
    assert_eq!(Provider::detect(env(&all[..3])), Some(Provider::Azure));
    assert_eq!(Provider::detect(env(&all[..2])), Some(Provider::Circleci));
}

#[test]
fn test_providers_have_names_and_parse_from_them() {
    assert_eq!(Provider::all().len(), 6);
    for (name, provider) in [
        ("github", Provider::Github),
        ("gitlab", Provider::Gitlab),
        ("azure", Provider::Azure),
        ("circleci", Provider::Circleci),
        ("jenkins", Provider::Jenkins),
        ("shell", Provider::Shell),
    ] {
        assert_eq!(name.parse::<Provider>(), Ok(provider));
        assert_eq!(provider.name(), name);
    }
    assert_eq!(
        "travis".parse::<Provider>(),
        Err(crate::Error::UnknownProvider {
            provider: "travis".to_string(),
            supported: "github, gitlab, azure, circleci, jenkins, shell".to_string()
        })
    );
}

#[test]
fn test_shell_exports_each_variable_quoted_with_the_double_quotes_escaped() {
    let vars = vars(&[("A", "x\"y"), ("B", "plain"), ("C", "")]);
    assert_eq!(
        Provider::Shell.format(&vars),
        "export A=\"x\\\"y\"\nexport B=\"plain\"\nexport C=\"\"\n"
    );
    assert_eq!(
        Provider::Circleci.format(&vars),
        Provider::Shell.format(&vars)
    );
}

#[test]
fn test_variables_are_sorted_by_name() {
    let vars = vars(&[("B", "2"), ("A", "1"), ("a", "3")]);
    assert_eq!(
        Provider::Shell.format(&vars),
        "export A=\"1\"\nexport B=\"2\"\nexport a=\"3\"\n"
    );
}

#[test]
fn test_gitlab_is_dotenv_with_values_quoted_when_they_need_it() {
    let vars = vars(&[
        ("A", "plain"),
        ("B", "has space"),
        ("C", "tab\there"),
        ("D", "q\"uote"),
        ("E", "it's"),
        ("F", "line\nbreak"),
    ]);
    assert_eq!(
        Provider::Gitlab.format(&vars),
        "A=plain\nB=\"has space\"\nC=\"tab\there\"\nD=\"q\\\"uote\"\nE=\"it's\"\nF=\"line\nbreak\"\n"
    );
}

#[test]
fn test_azure_sets_each_variable_with_a_logging_command() {
    assert_eq!(
        Provider::Azure.format(&sample()),
        "##vso[task.setvariable variable=VERSION]v2.5.3\n##vso[task.setvariable variable=VERSION_MAJOR]2\n##vso[task.setvariable variable=VERSION_PRERELEASE]\n"
    );
}

#[test]
fn test_jenkins_is_a_properties_file_with_escapes() {
    let vars = vars(&[
        ("A", "back\\slash"),
        ("B", "line\nbreak"),
        ("C", "cr\rtab\t"),
        ("D", "plain"),
    ]);
    assert_eq!(
        Provider::Jenkins.format(&vars),
        "A=back\\\\slash\nB=line\\nbreak\nC=cr\\rtab\\t\nD=plain\n"
    );
}

#[test]
fn test_github_shows_a_comment_and_the_pairs() {
    assert_eq!(
        Provider::Github.format(&sample()),
        "# GitHub Actions Output Variables\nVERSION=v2.5.3\nVERSION_MAJOR=2\nVERSION_PRERELEASE=\n"
    );
}

#[test]
fn test_the_github_files_get_their_own_lines() {
    let vars = vars(&[("VERSION_MAJOR", "2"), ("GIT_SHA_SHORT", "abc")]);
    assert_eq!(github_output(&vars), "git-sha-short=abc\nversion-major=2\n");
    assert_eq!(github_env(&vars), "GIT_SHA_SHORT=abc\nVERSION_MAJOR=2\n");
}

#[test]
fn test_the_summaries_count_the_variables() {
    assert_eq!(github_summary(14), "Set 14 variables in GitHub Actions\n");
    assert_eq!(circleci_summary(3), "Appended 3 variables to BASH_ENV\n");
}

#[test]
fn test_the_standard_variables_have_the_go_names_with_the_prefix() {
    let version = Version::parse("1.2.3-rc.1+b").unwrap();
    let variables = Variables {
        version: "v1.2.3-rc.1+b".to_string(),
        version_semver: "1.2.3-rc.1".to_string(),
        version_core: "1.2.3".to_string(),
        major: version.major().to_string(),
        minor: "2".to_string(),
        patch: "3".to_string(),
        revision: String::new(),
        prerelease: "rc.1".to_string(),
        metadata: "b".to_string(),
        git_sha: "abc1234def".to_string(),
        git_sha_short: "abc1234".to_string(),
        git_branch: "main".to_string(),
        build_number: "4".to_string(),
        dirty: "false".to_string(),
    };
    let map = variables.to_map("MYAPP_");
    assert_eq!(map.len(), 14);
    for (name, value) in [
        ("MYAPP_VERSION", "v1.2.3-rc.1+b"),
        ("MYAPP_VERSION_SEMVER", "1.2.3-rc.1"),
        ("MYAPP_VERSION_CORE", "1.2.3"),
        ("MYAPP_VERSION_MAJOR", "1"),
        ("MYAPP_VERSION_MINOR", "2"),
        ("MYAPP_VERSION_PATCH", "3"),
        ("MYAPP_VERSION_REVISION", ""),
        ("MYAPP_VERSION_PRERELEASE", "rc.1"),
        ("MYAPP_VERSION_METADATA", "b"),
        ("MYAPP_GIT_SHA", "abc1234def"),
        ("MYAPP_GIT_SHA_SHORT", "abc1234"),
        ("MYAPP_GIT_BRANCH", "main"),
        ("MYAPP_BUILD_NUMBER", "4"),
        ("MYAPP_DIRTY", "false"),
    ] {
        assert_eq!(map.get(name).map(String::as_str), Some(value), "{name}");
    }
    assert!(variables.to_map("").contains_key("VERSION"));
}

#[test]
fn test_the_branch_comes_from_the_first_ci_variable_that_has_one() {
    assert_eq!(
        branch(env(&[
            ("GITHUB_HEAD_REF", "feature/x"),
            ("GITHUB_REF_NAME", "merge")
        ])),
        Some("feature/x".to_string())
    );
    assert_eq!(
        branch(env(&[("GITHUB_REF_NAME", "main")])),
        Some("main".to_string())
    );
    assert_eq!(
        branch(env(&[("CI_COMMIT_REF_NAME", "gl")])),
        Some("gl".to_string())
    );
    assert_eq!(
        branch(env(&[("BUILD_SOURCEBRANCHNAME", "az")])),
        Some("az".to_string())
    );
    assert_eq!(
        branch(env(&[("CIRCLE_BRANCH", "circle")])),
        Some("circle".to_string())
    );
    assert_eq!(
        branch(env(&[("BRANCH_NAME", "jenkins")])),
        Some("jenkins".to_string())
    );
    assert_eq!(branch(env(&[])), None);
}

#[test]
fn test_an_empty_ci_variable_is_no_branch() {
    assert_eq!(
        branch(env(&[("GITHUB_HEAD_REF", ""), ("GITHUB_REF_NAME", "main")])),
        Some("main".to_string())
    );
    assert_eq!(branch(env(&[("GITHUB_HEAD_REF", "")])), None);
}
