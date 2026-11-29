Feature: The stamp a build carries

  A build's version is a stamp, a function of where HEAD is and whether the
  tree is clean, in the shape setuptools_scm uses, in SemVer: ordering in the
  pre-release, identity in the build metadata. On a version tag with a clean
  tree it is that tag, bare. Anything else is the target version, dev.<count>
  (the commits since the tag) and +g<hash>, with the UTC datetime (ISO 8601
  basic, with its Z) added to the metadata when the tree is dirty. Only
  dev.<count> orders builds: the hash is never in the pre-release.

    v1.2.3
    v1.2.4-dev.5+gabc1234
    v1.2.4-dev.5+gabc1234.20261127T143000Z
    v1.2.4-dev.0+gabc1234.20261127T143000Z      (on the tag, dirty)

  The stamp is what `output version` prints; with --format json it carries the
  stamp and its parts.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.2.3"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    And I create a git tag "v1.2.3"

  @new @readpath @writepath
  Scenario: HEAD on a version tag, clean, stamps as that tag
    When I run "versionator output version"
    Then the exit code should be 0
    And the output should be "v1.2.3"

  @new @readpath @writepath
  Scenario: Commits past the tag stamp as the next patch, dev, with the count and the commit
    Given I create 5 commits with message prefix "chore:"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.5\+g[0-9a-f]{7}$"

  @new @readpath @writepath
  Scenario: A dirty tree adds the datetime to the metadata
    Given I create 5 commits with message prefix "chore:"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.5\+g[0-9a-f]{7}\.\d{8}T\d{6}Z$"

  @new @readpath @writepath
  Scenario: A dirty tree on the tag is treated like ahead
    Given a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.0\+g[0-9a-f]{7}\.\d{8}T\d{6}Z$"

  # The rules are configuration, not built in; the spelling of removing them
  # is assumed. The datetime is what marks a dirty build.
  @new @assumed @readpath @writepath
  Scenario: A user may remove the metadata rules
    Given a config file with:
      """
      schema_version: 1
      prefix: v
      stamp:
        metadata: []
      """
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.0$"

  @new @readpath @writepath
  Scenario: The JSON carries dirty when the tree is clean
    When I run "versionator --format json output version"
    Then the output should contain "\"dirty\": false"

  @new @readpath @writepath
  Scenario: The JSON carries dirty when the tree is dirty
    Given a file "scratch.txt" with content "untracked"
    When I run "versionator --format json output version"
    Then the output should contain "\"dirty\": true"

  # The JSON's key names for the parts are assumed.
  @new @assumed @readpath @writepath
  Scenario: The JSON carries the stamp and its parts
    Given I create 5 commits with message prefix "chore:"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator --format json output version"
    Then the output should match pattern "(?s)\"stamp\": \"v1\.2\.4-dev\.5\+g[0-9a-f]{7}\.\d{8}T\d{6}Z\""
    And the output should contain "\"core\": \"1.2.3\""
    And the output should contain "\"prerelease\": \"\""
    And the output should contain "\"on_tag\": false"
    And the output should contain "\"dirty\": true"
    And the output should match pattern "(?s)\"hash\": \"[0-9a-f]{7,40}\""
    And the output should contain "\"latest_tag\": \"v1.2.3\""
    And the output should contain "\"latest_version\": \"1.2.3\""
    And the output should contain "\"commits_since\": 5"

  @new @readpath @writepath
  Scenario: A tag that is not a version is not the tag the stamp counts from
    Given I create 2 commits with message prefix "chore:"
    And I create a git tag "deploy-1"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.2\+g[0-9a-f]{7}$"

  @new @readpath @writepath
  Scenario: An annotated version tag at HEAD counts as the tag
    Given a VERSION file with version "1.2.4"
    And I create an annotated git tag "v1.2.4"
    When I run "versionator output version"
    Then the output should be "v1.2.4"

  # on_tag and tag.name are Rust-only variables: the Go build has no AtTag or TagName.
  @new @assumed @readpath @writepath
  Scenario: A template can tell a release from a build
    When I run "versionator output version -t '{{#on_tag}}release {{tag.name}}{{/on_tag}}{{^on_tag}}build{{/on_tag}}'"
    Then the output should be "release v1.2.3"

  @new @writepath
  Scenario: bump on a tagged HEAD has nothing to bump
    When I run "versionator bump"
    Then the exit code should be 0
    And the VERSION should have version "1.2.3"

  # A depth-1 clone cannot count the commits since a tag; the stamp declines
  # rather than give a wrong version.
  @new @readpath @writepath
  Scenario: A shallow clone off a tag is declined with the fix
    Given I create 2 commits with message prefix "chore:"
    And the history is cut to the last commit
    When I run "versionator output version"
    Then the exit code should be 48
    And the error output should contain "fetch-depth: 0"

  @new @readpath @writepath
  Scenario: A shallow clone on its tag still stamps as the tag
    Given the history is cut to the last commit
    When I run "versionator output version"
    Then the exit code should be 0
    And the output should be "v1.2.3"

  # CI checks out a detached HEAD; the branch comes from its variables.
  @new @readpath @writepath
  Scenario: A detached HEAD takes its branch from the CI variables
    Given a committed config file with:
      """
      schema_version: 1
      prefix: v
      stamp:
        prerelease:
          - when: ["branch:feature/*"]
            value: "{branch}"
      """
    And I create a commit with message "chore: work"
    And HEAD is detached
    And the environment variable "GITHUB_REF_NAME" is "feature/x"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.[0-9]+\.feature-x\+g[0-9a-f]{7}$"

  @new @readpath @writepath
  Scenario: A detached HEAD with no CI branch matches no branch rule
    Given a committed config file with:
      """
      schema_version: 1
      prefix: v
      stamp:
        prerelease:
          - when: ["branch:feature/*"]
            value: "{branch}"
      """
    And I create a commit with message "chore: work"
    And HEAD is detached
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.[0-9]+\+g[0-9a-f]{7}$"

