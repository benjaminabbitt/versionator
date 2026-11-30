Feature: Pre-release and Metadata Management
  As a software developer
  I want to manage pre-release identifiers and build metadata
  So that I can follow SemVer 2.0.0 specification

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"
  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set prerelease when stable is true
    When I run "versionator config prerelease set alpha"
    Then the VERSION should have prerelease "alpha"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Clear prerelease when stable is true
    Given a VERSION file with prefix "v", version "1.0.0" and prerelease "alpha"
    When I run "versionator config prerelease clear"
    Then the VERSION should have prerelease ""
    And the exit code should be 0

  # changed: status stays and reports the declared pre-release (assumed); there is no stable mode
  @changed @assumed
  Scenario: Prerelease status shows stable mode
    Given a VERSION file with prefix "v", version "1.0.0" and prerelease "rc.1"
    When I run "versionator config prerelease status"
    Then the output should contain "rc.1"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set metadata when stable is true
    When I run "versionator config metadata set build42"
    Then the exit code should be 0

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Clear metadata when stable is true
    Given a VERSION file with prefix "v", version "1.0.0" and metadata "build.123"
    When I run "versionator config metadata clear"
    Then the VERSION should have metadata ""
    And the exit code should be 0

  # changed: status stays and reports the declared metadata (assumed); there is no stable mode
  @changed @assumed
  Scenario: Metadata status shows stable mode
    Given a VERSION file with prefix "v", version "1.0.0" and metadata "20241212"
    When I run "versionator config metadata status"
    Then the output should contain "20241212"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Full SemVer with prerelease and metadata
    When I run "versionator config prerelease set alpha.1"
    And I run "versionator config metadata set build.42"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0-alpha\.1(\.dev\.\d+)?\+build\.42"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Prerelease with dots separator
    When I run "versionator config prerelease set alpha.1.test"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0-alpha\.1\.test"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Metadata with dots separator
    When I run "versionator config metadata set 2024.12.25.abc1234"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0(-dev\.\d+)?\+2024\.12\.25\.abc1234"
