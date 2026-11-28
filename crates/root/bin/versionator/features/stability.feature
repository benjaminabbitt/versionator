Feature: Stability Settings
  As a software developer
  I want to control whether pre-release and metadata are stored in VERSION or generated dynamically
  So that I can support both release and continuous-delivery workflows

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"
    And I create a git tag "v1.0.0"
    And I create a commit with message "feat: new feature"

  # Default behavior (stable: false)
  # changed: the default source is the template; read with config <kind> source
  @changed @assumed
  Scenario: Default stability is false for both prerelease and metadata
    When I run "versionator config prerelease source"
    Then the output should contain "template"
    When I run "versionator config metadata source"
    Then the output should contain "template"

  # changed: stable: true|false is source: file|template
  @changed @assumed @undecided
  Scenario: Default templates are applied when stable is false
    Given a config file with:
      """
      schema_version: 1
      prerelease:
        template: "alpha"
        source: template
      metadata:
        template: "build42"
        source: template
      """
    When I run "versionator output ci --format=shell"
    Then the output should contain 'VERSION_PRERELEASE="alpha"'
    And the output should contain 'VERSION_METADATA="build42"'

  # Setting stability
  # changed: config <kind> source file replaces config <kind> stable true
  @changed @assumed
  Scenario: Set prerelease stability to true
    When I run "versionator config prerelease source file"
    Then the exit code should be 0
    When I run "versionator config prerelease source"
    Then the output should contain "file"

  # changed: config <kind> source file replaces config <kind> stable true
  @changed @assumed
  Scenario: Set metadata stability to true
    When I run "versionator config metadata source file"
    Then the exit code should be 0
    When I run "versionator config metadata source"
    Then the output should contain "file"

  # Set command behavior with stability
  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Set prerelease succeeds when stable is true
    Given a config file with:
      """
      schema_version: 1
      prerelease:
        source: file
      """
    When I run "versionator config prerelease set alpha"
    Then the exit code should be 0
    And the VERSION should have prerelease "alpha"

  # changed: the refusal names the key: source
  @changed @assumed
  Scenario: Set prerelease fails when stable is false
    Given a config file with:
      """
      schema_version: 1
      prerelease:
        template: "dynamic"
        source: template
      """
    When I run "versionator config prerelease set alpha"
    Then the exit code should not be 0
    And the output should contain "source: template"

  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Set prerelease with force sets template when stable is false
    Given a config file with:
      """
      schema_version: 1
      prerelease:
        template: "old"
        source: template
      """
    When I run "versionator config prerelease set newvalue --force"
    Then the exit code should be 0
    When I run "versionator config prerelease template"
    Then the output should contain "newvalue"

  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Set metadata succeeds when stable is true
    Given a config file with:
      """
      schema_version: 1
      metadata:
        source: file
      """
    When I run "versionator config metadata set build123"
    Then the exit code should be 0
    And the VERSION should have metadata "build123"

  # changed: the refusal names the key: source
  @changed @assumed
  Scenario: Set metadata fails when stable is false
    Given a config file with:
      """
      schema_version: 1
      metadata:
        template: "dynamic"
        source: template
      """
    When I run "versionator config metadata set build123"
    Then the exit code should not be 0
    And the output should contain "source: template"

  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Set metadata with force sets template when stable is false
    Given a config file with:
      """
      schema_version: 1
      metadata:
        template: "old"
        source: template
      """
    When I run "versionator config metadata set newvalue --force"
    Then the exit code should be 0
    When I run "versionator config metadata template"
    Then the output should contain "newvalue"

  # Clear command behavior
  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Clear prerelease succeeds when stable is true
    Given a VERSION file with prefix "", version "1.0.0" and prerelease "alpha"
    And a config file with:
      """
      schema_version: 1
      prerelease:
        source: file
      """
    When I run "versionator config prerelease clear"
    Then the exit code should be 0
    And the VERSION should have prerelease ""

  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Clear prerelease fails when stable is false
    Given a config file with:
      """
      schema_version: 1
      prerelease:
        template: "dynamic"
        source: template
      """
    When I run "versionator config prerelease clear"
    Then the exit code should not be 0

  # Emit command with stability
  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Emit uses templates when stable is false
    Given a config file with:
      """
      schema_version: 1
      prerelease:
        template: "dev"
        source: template
      metadata:
        template: "hash123"
        source: template
      """
    When I run "versionator output emit --template '{{MajorMinorPatch}}{{PreReleaseWithDash}}{{MetadataWithPlus}}'"
    Then the output should contain "1.0.0-dev+hash123"

  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Emit uses VERSION file when stable is true
    Given a VERSION file with prefix "", version "1.0.0" and prerelease "rc.1"
    And a config file with:
      """
      schema_version: 1
      prerelease:
        template: "ignored"
        source: file
      metadata:
        template: "ignored"
        source: file
      """
    When I run "versionator output emit --template '{{MajorMinorPatch}}{{PreReleaseWithDash}}'"
    Then the output should contain "1.0.0-rc.1"

  # Mixed stability
  # changed: stable: true|false is source: file|template
  @changed @assumed
  Scenario: Mixed stability - prerelease stable, metadata dynamic
    Given a VERSION file with prefix "", version "2.0.0" and prerelease "beta"
    And a config file with:
      """
      schema_version: 1
      prerelease:
        source: file
      metadata:
        template: "dynamic-meta"
        source: template
      """
    When I run "versionator output emit --template '{{MajorMinorPatch}}{{PreReleaseWithDash}}{{MetadataWithPlus}}'"
    Then the output should contain "2.0.0-beta+dynamic-meta"
