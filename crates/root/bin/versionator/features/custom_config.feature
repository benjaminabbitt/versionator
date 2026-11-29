Feature: Custom Variables and Configuration
  As a software developer
  I want to manage custom variables and configuration
  So that I can use project-specific values in version templates

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"

  # Custom variable management
  @parity
  Scenario: Set custom variable
    When I run "versionator config custom set AppName MyApplication"
    Then the exit code should be 0

  @parity
  Scenario: Get custom variable
    When I run "versionator config custom set BuildEnv production"
    And I run "versionator config custom get BuildEnv"
    Then the output should contain "production"

  @parity
  Scenario: List custom variables
    When I run "versionator config custom set Var1 value1"
    And I run "versionator config custom set Var2 value2"
    And I run "versionator config custom list"
    Then the output should contain "Var1"
    And the output should contain "Var2"

  @parity
  Scenario: Delete custom variable
    When I run "versionator config custom set TempVar tempvalue"
    And I run "versionator config custom delete TempVar"
    Then the exit code should be 0

  @parity
  Scenario: Use custom variable in template
    When I run "versionator config custom set Environment staging"
    And I run "versionator output version -t '{{MajorMinorPatch}}-{{Environment}}'"
    Then the output should be "1.0.0-staging"

  @parity
  Scenario: Override custom variable with --set flag
    When I run "versionator config custom set Env dev"
    And I run "versionator output version -t '{{MajorMinorPatch}}-{{Env}}' --set Env=prod"
    Then the output should be "1.0.0-prod"

  @parity @readpath @writepath
  Scenario: Multiple --set flags
    When I run "versionator output version -t '{{Var1}}-{{Var2}}' --set Var1=hello --set Var2=world"
    Then the output should be "hello-world"

  # Init command
  @parity @writepath
  Scenario: Init with force overwrites VERSION file
    When I run "versionator init --force --version 2.0.0"
    Then the exit code should be 0
    And the file "VERSION" should contain "2.0.0"

  @parity @writepath
  Scenario: Init with config creates config file
    When I run "versionator init --force --config"
    Then the exit code should be 0
    And the file ".versionator.yaml" should exist
    And the file ".versionator.yaml" should contain "prefix:"

  # Vars command
  # changed: the variables are snake_case (the old names are aliases)
  @changed @assumed @readpath @writepath
  Scenario: Show template variables
    When I run "versionator config vars"
    Then the exit code should be 0
    And the output should contain "major"
    And the output should contain "minor"
    And the output should contain "patch"

  # changed: the variables are snake_case (the old names are aliases)
  @changed @assumed @readpath @writepath
  Scenario: Vars shows VCS info
    When I run "versionator config vars"
    Then the output should contain "short_hash"
    And the output should contain "branch_name"

  # changed: the variables are snake_case (the old names are aliases)
  @changed @assumed @readpath @writepath
  Scenario: Vars shows build timestamps
    When I run "versionator config vars"
    Then the output should contain "build.date_time_utc"
    And the output should contain "build.year"

  @new @writepath @assumed
  Scenario: init does not replace a VERSION file without --force
    When I run "versionator init"
    Then the exit code should be 48
    And the error output should contain "already exists"
    And the file "VERSION" should contain "1.0.0"

  @new @writepath @assumed
  Scenario: init writes a configuration that names its schema
    When I run "versionator init --force --config"
    Then the exit code should be 0
    And the file ".versionator.yaml" should contain "schema_version: 1"

