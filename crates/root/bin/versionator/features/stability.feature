Feature: Stability Settings
  As a software developer
  I want the pre-release and metadata the VERSION file declares to be set, cleared and emitted
  So that a build's declared version is one thing, and the stamp's identifiers come after it

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"
    And I create a git tag "v1.0.0"
    And I create a commit with message "feat: new feature"
  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set prerelease succeeds when stable is true
    When I run "versionator config prerelease set alpha"
    Then the exit code should be 0
    And the VERSION should have prerelease "alpha"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set metadata succeeds when stable is true
    When I run "versionator config metadata set build123"
    Then the exit code should be 0
    And the VERSION should have metadata "build123"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Clear prerelease succeeds when stable is true
    Given a VERSION file with prefix "", version "1.0.0" and prerelease "alpha"
    When I run "versionator config prerelease clear"
    Then the exit code should be 0
    And the VERSION should have prerelease ""

  # changed: emit uses the VERSION file's pre-release; no configuration
  @changed @readpath @writepath
  Scenario: Emit uses VERSION file when stable is true
    Given a VERSION file with prefix "", version "1.0.0" and prerelease "rc.1"
    And I commit the VERSION changes
    And I create a git tag "v1.0.0-rc.1"
    When I run "versionator output emit --template '{{MajorMinorPatch}}{{PreReleaseWithDash}}'"
    Then the output should contain "1.0.0-rc.1"
