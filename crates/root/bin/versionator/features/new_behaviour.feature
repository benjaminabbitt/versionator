Feature: The stamp a build carries

  A build's version is a stamp, a function of where HEAD is and whether the
  tree is clean. On a version tag with a clean tree it is that tag, bare.
  Anything else targets the next patch: a dev pre-release counting the commits
  since the tag and naming the commit, then a datetime when the tree is dirty.
  The default template also ships a metadata rule, when: dirty -> dirty, so a
  dirty stamp ends +dirty; a user can remove the rule, and the JSON always
  carries dirty.

    v1.2.3
    v1.2.4-dev.5.gabc1234
    v1.2.4-dev.5.gabc1234.20261127T143000Z+dirty
    v1.2.4-dev.0.gabc1234.20261127T143000Z+dirty   (on the tag, dirty)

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

  @new
  Scenario: HEAD on a version tag, clean, stamps as that tag
    When I run "versionator output version"
    Then the exit code should be 0
    And the output should be "v1.2.3"

  @new
  Scenario: Commits past the tag stamp as the next patch, dev, with the count and the commit
    Given I create 5 commits with message prefix "chore:"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.5\.g[0-9a-f]{7}$"

  @new
  Scenario: A dirty tree adds a datetime and the dirty marker
    Given I create 5 commits with message prefix "chore:"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.5\.g[0-9a-f]{7}\.\d{8}T\d{6}Z\+dirty$"

  @new
  Scenario: A dirty tree on the tag is treated like ahead
    Given a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.0\.g[0-9a-f]{7}\.\d{8}T\d{6}Z\+dirty$"

  # The rule is configuration, not built in; the spelling of removing it is assumed.
  @new @assumed
  Scenario: Removing the dirty rule drops the marker
    Given a config file with:
      """
      schema_version: 1
      prefix: v
      stamp:
        metadata: []
      """
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.0\.g[0-9a-f]{7}\.\d{8}T\d{6}Z$"

  @new
  Scenario: The JSON carries dirty when the tree is clean
    When I run "versionator --format json output version"
    Then the output should contain "\"dirty\": false"

  @new
  Scenario: The JSON carries dirty when the tree is dirty
    Given a file "scratch.txt" with content "untracked"
    When I run "versionator --format json output version"
    Then the output should contain "\"dirty\": true"

  # The JSON's key names for the parts are assumed.
  @new @assumed
  Scenario: The JSON carries the stamp and its parts
    Given I create 5 commits with message prefix "chore:"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator --format json output version"
    Then the output should match pattern "(?s)\"stamp\": \"v1\.2\.4-dev\.5\.g[0-9a-f]{7}\.\d{8}T\d{6}Z\+dirty\""
    And the output should contain "\"core\": \"1.2.3\""
    And the output should contain "\"prerelease\": \"\""
    And the output should contain "\"on_tag\": false"
    And the output should contain "\"dirty\": true"
    And the output should match pattern "(?s)\"hash\": \"[0-9a-f]{7,40}\""
    And the output should contain "\"latest_tag\": \"v1.2.3\""
    And the output should contain "\"commits_since\": 5"

  @new
  Scenario: A tag that is not a version is not the tag the stamp counts from
    Given I create 2 commits with message prefix "chore:"
    And I create a git tag "deploy-1"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.2\.g[0-9a-f]{7}$"

  @new
  Scenario: An annotated version tag at HEAD counts as the tag
    Given I create an annotated git tag "v1.2.4"
    When I run "versionator output version"
    Then the output should be "v1.2.4"

  # on_tag and tag.name are Rust-only variables: the Go build has no AtTag or TagName.
  @new @assumed
  Scenario: A template can tell a release from a build
    When I run "versionator output version -t '{{#on_tag}}release {{tag.name}}{{/on_tag}}{{^on_tag}}build{{/on_tag}}'"
    Then the output should be "release v1.2.3"

  @new
  Scenario: bump on a tagged HEAD has nothing to bump
    When I run "versionator bump"
    Then the exit code should be 0
    And the VERSION should have version "1.2.3"
