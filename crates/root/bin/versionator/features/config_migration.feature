Feature: The Go configuration is read as generation 0

  The Go program's .versionator.yaml has no schema_version. It is read as
  generation 0 and carried up in memory: its templates become stamp rules, its
  branch versioning becomes branch rules, and every key that has no place in
  the current format is said, never dropped silently. The file is never
  rewritten.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.2.3"
    And a committed config file with:
      """
      prefix: v
      """
    And I create a git tag "v1.2.3"

  @new @readpath @writepath @assumed
  Scenario: A pre-release template becomes a rule with the new placeholders
    Given a committed config file with:
      """
      prefix: v
      prerelease:
        template: "alpha-{{CommitsSinceTag}}"
      """
    And I create a commit with message "chore: work"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.2\.alpha-2\+g[0-9a-f]{7}$"

  @new @readpath @writepath @assumed
  Scenario: A template naming what a rule cannot hold keeps the rest and warns
    Given a committed config file with:
      """
      prefix: v
      prerelease:
        template: "x-{{CommitAuthor}}-{{ShortHash}}"
      """
    And I create a commit with message "chore: work"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.2\.x--[0-9a-f]{7}\+g[0-9a-f]{7}$"
    And the error output should contain "CommitAuthor"

  @new @readpath @writepath @assumed
  Scenario: The stable keys are dropped with a warning that names the one model
    Given a committed config file with:
      """
      prefix: v
      prerelease:
        stable: true
      """
    When I run "versionator output version"
    Then the exit code should be 0
    And the error output should contain "prerelease.stable"
    And the error output should contain "VERSION file holds the declared pre-release"

  @new @readpath @writepath @assumed
  Scenario: Branch versioning becomes a rule that matches off the main branches
    Given a committed config file with:
      """
      prefix: v
      branchVersioning:
        enabled: true
        mode: append
      """
    And I create a commit with message "chore: work"
    And HEAD is detached
    And the environment variable "GITHUB_REF_NAME" is "feature/x"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.2\.feature-x-2\+g[0-9a-f]{7}$"
    And the error output should contain "branchVersioning.mode"

  @new @readpath @writepath @assumed
  Scenario: Branch versioning leaves a main branch alone
    Given a committed config file with:
      """
      prefix: v
      branchVersioning:
        enabled: true
      """
    And I create a commit with message "chore: work"
    When I run "versionator output version"
    Then the output should match pattern "^v1\.2\.4-dev\.2\+g[0-9a-f]{7}$"

  @new @readpath @writepath @assumed
  Scenario: A key no generation knows is named
    Given a committed config file with:
      """
      prefix: v
      futureThing:
        on: true
      """
    When I run "versionator output version"
    Then the exit code should be 0
    And the error output should contain "futureThing"

  @new @readpath @writepath @assumed
  Scenario: Updates and the release block survive the migration unread
    Given a committed config file with:
      """
      prefix: v
      release:
        createBranch: false
      updates:
        - file: package.json
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator output version"
    Then the exit code should be 0
    And the error output should not contain "updates"
    And the error output should not contain "createBranch"
