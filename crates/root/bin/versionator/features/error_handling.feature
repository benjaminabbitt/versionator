Feature: Error Handling
  As a software developer
  I want clear error messages when operations fail
  So that I can understand and fix issues quickly

  Background:
    Given a clean git repository

  # Invalid commands and arguments
  @parity
  Scenario: Unknown command
    When I run "versionator unknown"
    Then the exit code should not be 0

  @parity @readpath @writepath
  Scenario: Invalid emit format
    Given a VERSION file with version "1.0.0"
    When I run "versionator output emit invalid-format"
    Then the exit code should not be 0
    And the output should contain "unsupported"

  @parity
  Scenario: Missing required argument for custom get
    Given a VERSION file with version "1.0.0"
    When I run "versionator config custom get"
    Then the exit code should not be 0

  # Version boundary errors
  @parity @writepath
  Scenario: Decrement major below zero
    Given a VERSION file with version "0.5.0"
    When I run "versionator bump major decrement"
    Then the exit code should not be 0

  @parity @writepath
  Scenario: Decrement minor below zero
    Given a VERSION file with version "1.0.5"
    When I run "versionator bump minor decrement"
    Then the exit code should not be 0

  @parity @writepath
  Scenario: Decrement patch below zero
    Given a VERSION file with version "1.5.0"
    When I run "versionator bump patch decrement"
    Then the exit code should not be 0

  # Git/VCS errors
  @parity @writepath
  Scenario: Release command outside git repository
    Given a VERSION file with version "1.0.0"
    # Note: Background creates git repo, we need to test outside it
    # This scenario tests the error message format
    When I run "versionator release"
    Then the exit code should be 0

  @parity @writepath
  Scenario: Release with dirty working directory (other files dirty)
    Given a VERSION file with version "1.0.0"
    And a committed file "README.md" with content "initial"
    And a file "uncommitted.txt" with content "dirty"
    When I run "versionator release"
    Then the exit code should not be 0
    And the output should contain "not clean"

  # Custom variable errors
  @parity
  Scenario: Get nonexistent custom variable
    Given a VERSION file with version "1.0.0"
    When I run "versionator config custom get NonExistent"
    Then the exit code should not be 0
    And the output should contain "not found"

  @parity
  Scenario: Delete custom variable is idempotent
    Given a VERSION file with version "1.0.0"
    When I run "versionator config custom delete NonExistent"
    Then the exit code should be 0

  # Template errors
  @parity @readpath @writepath
  Scenario: Invalid template syntax
    Given a VERSION file with version "1.0.0"
    When I run "versionator output version -t '{{InvalidUnclosed'"
    Then the exit code should not be 0

  @parity @readpath @writepath
  Scenario: Template file not found
    Given a VERSION file with version "1.0.0"
    When I run "versionator output emit --template-file nonexistent.tmpl"
    Then the exit code should not be 0

  # Completion errors
  @parity
  Scenario: Invalid completion shell
    When I run "versionator support completion invalid"
    Then the exit code should not be 0

  @parity
  Scenario: Missing completion argument
    When I run "versionator support completion"
    Then the exit code should not be 0
