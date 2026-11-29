Feature: The five known Go bugs, fixed

  The Go build gets each of these wrong, and the rewrite must not. They run
  against the Go binary only to prove the harness sees the bug: every
  scenario here is expected to FAIL there, in its assertion, for the reason
  its comment gives.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"
    And I create a git tag "v1.0.0"

  # Go: bump adds its level to the VERSION file's current value, so a second
  # run counts the same commits again and the version climbs (1.2.0).
  @bugfix @writepath
  Scenario: Running bump twice over the same commits bumps once
    When I create a commit with message "feat: add new feature"
    And I run "versionator bump"
    And I run "versionator bump"
    Then the VERSION should have version "1.1.0"

  # Go: release --force is accepted and then ignored; creating the tag fails
  # with "tag already exists", so the tag cannot be moved.
  @bugfix @writepath
  Scenario: release --force moves an existing tag to HEAD
    When I create a commit with message "chore: another commit"
    And I run "versionator release --no-branch --force"
    Then the exit code should be 0
    And the tag "v1.0.0" should point to HEAD

  # Go: any tag counts as the last tag, so the deploy marker hides the
  # feature commit before it and the bump is a patch (1.0.1).
  @bugfix @writepath
  Scenario: A tag that is not a version is not the last release
    When I create a commit with message "feat: new feature"
    And I create a git tag "deploy-1"
    And I create a commit with message "fix: bug fix"
    And I run "versionator bump"
    Then the VERSION should have version "1.1.0"

  # Go: output version leaves the pre-release and metadata out of a template
  # that output emit renders in full (1.2.3 against 1.2.3-rc.1+b.5).
  @bugfix @readpath @writepath
  Scenario: output version and output emit render a template alike
    Given a file "VERSION" with content "v1.2.3-rc.1+b.5"
    And a committed config file with:
      """
      schema_version: 1
      stamp:
        metadata: []
      """
    When I run "versionator output emit -t '{{MajorMinorPatch}}{{PreReleaseWithDash}}{{MetadataWithPlus}}'"
    And I note the output
    And I run "versionator output version -t '{{MajorMinorPatch}}{{PreReleaseWithDash}}{{MetadataWithPlus}}'"
    Then the output should be the noted output

  # Go: a command that edits the configuration rewrites the whole file from a
  # struct, so every comment in it is lost.
  @bugfix
  Scenario: Editing the configuration keeps its comments
    Given a committed config file with:
      """
      # keep me
      custom:
        A: "1" # trailing
      """
    When I run "versionator config custom set B 2"
    Then the exit code should be 0
    And the file ".versionator.yaml" should contain "# keep me"
    And the file ".versionator.yaml" should contain "# trailing"
