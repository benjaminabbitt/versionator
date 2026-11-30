@smoke
Feature: The binary under test answers

  Every acceptance scenario drives a versionator binary as a black box. The
  binary comes from the environment (VERSIONATOR_TEST_BINARY), so the same
  scenarios run against the Rust build and, while the Go tree stands, against
  its build: a scenario that passes on both says the two behave alike. Without
  a binary the suite proves nothing, so this scenario is the harness's own
  check that it is wired to one.

  Scenario: The binary reports its version
    When I run "versionator --version"
    Then the exit code should be 0
    And the output should match pattern "^versionator "

  # The release workflow names its files by `versionator --format json version`.
  @new
  Scenario: version prints the program's own version as JSON
    When I run "versionator --format json version"
    Then the exit code should be 0
    And the output should contain "\"name\": \"versionator\""
    And the output should contain "\"version\":"
