Feature: What a commit message asks of the version

  Two things the Go build gets wrong: a BREAKING CHANGE footer counts only
  under a conventional header, and a +semver: marker matches by prefix, so
  +semver:majority is a major. Here a footer counts on any message and a marker
  is a whole word. An explicit marker still wins over everything else.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"
    And I create a git tag "v1.0.0"

  # Go: a footer under a message with no conventional header is ignored.
  @bugfix @writepath
  Scenario: A BREAKING CHANGE footer counts on any message
    When I create a commit with message:
      """
      tidy the parser

      BREAKING CHANGE: the api moved
      """
    And I run "versionator bump"
    Then the VERSION should have version "2.0.0"

  # Go: +semver:majority is read as +semver:major.
  @bugfix @writepath
  Scenario: +semver:majority is not a marker
    When I create a commit with message "chore: stuff +semver:majority"
    And I run "versionator bump"
    Then the VERSION should have version "1.0.0"

  @parity @writepath
  Scenario: An explicit marker wins over a footer
    When I create a commit with message:
      """
      feat!: big change

      BREAKING CHANGE: the api moved

      +semver:patch
      """
    And I run "versionator bump"
    Then the VERSION should have version "1.0.1"
