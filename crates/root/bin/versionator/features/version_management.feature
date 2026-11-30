Feature: Version Management
  As a software developer
  I want to manage semantic versions in my project
  So that I can track releases and communicate changes to users

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"

  @parity @readpath @writepath
  Scenario: Display current version
    When I run "versionator output version"
    Then the output should match pattern "^1\.0\.0"
    And the exit code should be 0

  # changed: the prefix comes from config, not from the VERSION file or a --prefix flag
  @changed @readpath @writepath
  Scenario: Display version with prefix
    Given a VERSION file with version "1.2.3"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator output version -t '{{Prefix}}{{MajorMinorPatch}}'"
    Then the output should be "v1.2.3"
    And the exit code should be 0

  @parity @writepath
  Scenario: Increment major version
    When I run "versionator bump major increment"
    And I run "versionator output version"
    Then the output should match pattern "^2\.0\.0"

  @parity @writepath
  Scenario: Increment minor version
    When I run "versionator bump minor increment"
    And I run "versionator output version"
    Then the output should match pattern "^1\.1\.0"

  @parity @writepath
  Scenario: Increment patch version
    When I run "versionator bump patch increment"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.1"

  @parity @writepath
  Scenario: Multiple version increments
    When I run "versionator bump patch increment"
    And I run "versionator bump patch increment"
    And I run "versionator bump patch increment"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.3"

  @parity @writepath
  Scenario: Major reset resets minor and patch
    Given a VERSION file with version "1.5.3"
    When I run "versionator bump major increment"
    And I run "versionator output version"
    Then the output should match pattern "^2\.0\.0"

  @parity @writepath
  Scenario: Minor reset resets patch
    Given a VERSION file with version "1.5.3"
    When I run "versionator bump minor increment"
    And I run "versionator output version"
    Then the output should match pattern "^1\.6\.0"

  @parity @readpath @writepath
  Scenario: Version with custom template
    Given a VERSION file with version "2.1.0"
    When I run "versionator output version -t '{{Major}}.{{Minor}}'"
    Then the output should be "2.1"

  # changed: the prefix is config's, never the VERSION file's
  @changed
  Scenario: Set prefix
    When I run "versionator config prefix set v"
    Then the VERSION should have prefix ""
    And the file ".versionator.yaml" should contain "prefix: v"

  # changed: the prefix is config's, never the VERSION file's
  @changed
  Scenario: Clear prefix
    Given a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator config prefix disable"
    Then the file ".versionator.yaml" should not contain "prefix: v"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set prerelease
    When I run "versionator config prerelease set alpha"
    Then the VERSION should have prerelease "alpha"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set prerelease with identifier
    When I run "versionator config prerelease set beta.1"
    Then the VERSION should have prerelease "beta.1"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Clear prerelease
    Given a VERSION file with prefix "v", version "1.0.0" and prerelease "alpha"
    When I run "versionator config prerelease clear"
    Then the VERSION should have prerelease ""

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Set metadata
    When I run "versionator config metadata set build.123"
    Then the VERSION should have metadata "build.123"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Clear metadata
    Given a VERSION file with prefix "v", version "1.0.0" and metadata "build.456"
    When I run "versionator config metadata clear"
    Then the VERSION should have metadata ""

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Version with prerelease
    When I run "versionator config prerelease set rc.1"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0-rc\.1"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Version with metadata
    When I run "versionator config metadata set 20241212"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0(-dev\.\d+)?\+20241212"

  # changed: the VERSION file holds the declared pre-release and metadata; set and clear need no configuration
  @changed
  Scenario: Version with prerelease and metadata
    When I run "versionator config prerelease set alpha"
    And I run "versionator config metadata set build.1"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0-alpha(\.dev\.\d+)?\+build\.1"

  @parity @writepath
  Scenario: Incrementing clears prerelease
    Given a VERSION file with prefix "v", version "1.0.0" and prerelease "alpha"
    When I run "versionator bump patch increment"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.1"

  # Decrement scenarios
  @parity @writepath
  Scenario: Decrement major version
    Given a VERSION file with version "2.0.0"
    When I run "versionator bump major decrement"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.0"

  @parity @writepath
  Scenario: Decrement minor version
    Given a VERSION file with version "1.5.0"
    When I run "versionator bump minor decrement"
    And I run "versionator output version"
    Then the output should match pattern "^1\.4\.0"

  @parity @writepath
  Scenario: Decrement patch version
    Given a VERSION file with version "1.0.5"
    When I run "versionator bump patch decrement"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.4"

  @parity @writepath
  Scenario: Decrement using short alias
    Given a VERSION file with version "1.0.5"
    When I run "versionator bump patch decrement"
    And I run "versionator output version"
    Then the output should match pattern "^1\.0\.4"

  @parity @writepath
  Scenario: Cannot decrement below zero
    Given a VERSION file with version "0.0.0"
    When I run "versionator bump major decrement"
    Then the exit code should not be 0

  # Prefix enable/status scenarios
  # changed: the prefix is config's, never the VERSION file's
  @changed
  Scenario: Enable prefix with default value
    When I run "versionator config prefix enable"
    Then the VERSION should have prefix ""
    And the file ".versionator.yaml" should contain "prefix: v"

  @parity
  Scenario: Prefix status when enabled
    When I run "versionator config prefix set v"
    And I run "versionator config prefix status"
    Then the output should contain "ENABLED"
    And the output should contain "v"

  @parity
  Scenario: Prefix status when disabled
    When I run "versionator config prefix status"
    Then the output should contain "DISABLED"
