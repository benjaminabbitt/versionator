Feature: Breaking changes before 1.0.0

  Convention treats 0.y.z as unstable. While major is 0, a breaking change
  bumps the minor (0.4.2 -> 0.5.0) and a feature bumps the patch, so a 0.x
  project does not leap to 1.0.0 by accident. `+semver:major` still forces
  1.0.0, and bump.pre_1_0 set to strict gives the plain SemVer reading back.
  The Go build always bumps the major for a breaking change.

  Background:
    Given a clean git repository
    And a VERSION file with version "0.4.2"
    And I create a git tag "v0.4.2"

  # Go: 1.0.0.
  @changed @writepath
  Scenario: A breaking change at 0.4.2 bumps the minor
    When I create a commit with message "feat!: breaking change"
    And I run "versionator bump"
    Then the VERSION should have version "0.5.0"

  # Go: a feature bumps the minor (0.5.0).
  @changed @writepath
  Scenario: A feature at 0.4.2 bumps the patch
    When I create a commit with message "feat: add new feature"
    And I run "versionator bump"
    Then the VERSION should have version "0.4.3"

  @parity @writepath
  Scenario: A fix at 0.4.2 bumps the patch
    When I create a commit with message "fix: resolve bug"
    And I run "versionator bump"
    Then the VERSION should have version "0.4.3"

  @parity @writepath
  Scenario: +semver:major at 0.4.2 forces 1.0.0
    When I create a commit with message "chore: stuff +semver:major"
    And I run "versionator bump"
    Then the VERSION should have version "1.0.0"

  # Go: no such key; a breaking change is always major.
  @changed @assumed @writepath
  Scenario: Strict mode at 0.4.2 reads a breaking change as major
    Given a committed config file with:
      """
      schema_version: 1
      bump:
        pre_1_0: strict
      """
    When I create a commit with message "feat!: breaking change"
    And I run "versionator bump"
    Then the VERSION should have version "1.0.0"

  @changed @assumed @writepath
  Scenario: Strict mode at 0.4.2 bumps the minor for a feature
    Given a committed config file with:
      """
      schema_version: 1
      bump:
        pre_1_0: strict
      """
    When I create a commit with message "feat: add new feature"
    And I run "versionator bump"
    Then the VERSION should have version "0.5.0"

  @parity @writepath
  Scenario: A breaking change at 1.4.2 bumps the major
    Given a VERSION file with version "1.4.2"
    And I create a git tag "v1.4.2"
    When I create a commit with message "feat!: breaking change"
    And I run "versionator bump"
    Then the VERSION should have version "2.0.0"
