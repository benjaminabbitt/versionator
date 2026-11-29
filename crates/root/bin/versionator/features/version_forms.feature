Feature: The forms of a version the VERSION file takes

  Valid SemVer is accepted whatever its identifiers. The Go build's lexer
  refuses an identifier that starts with v or V, a Go pseudo-version and a
  metadata identifier of digits and a dash. A wildcard is not a version.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"

  # Go: unexpected token "v".
  @bugfix @writepath
  Scenario: set accepts a pre-release identifier that starts with v
    When I run "versionator set 1.0.0-vendor"
    Then the exit code should be 0
    And the file "VERSION" should contain "1.0.0-vendor"

  # Go: unexpected token "-".
  @bugfix @writepath
  Scenario: set accepts a Go pseudo-version
    When I run "versionator set 0.0.0-20191109021931-daa7c04131f5"
    Then the exit code should be 0
    And the file "VERSION" should contain "0.0.0-20191109021931-daa7c04131f5"

  # Go: unexpected token "-".
  @bugfix @writepath
  Scenario: set accepts metadata of digits and a dash
    When I run "versionator set 1.0.0+5-x"
    Then the exit code should be 0
    And the file "VERSION" should contain "1.0.0+5-x"

  @parity @writepath
  Scenario: set refuses a wildcard
    When I run "versionator set 1.0.*"
    Then the exit code should not be 0
    And the VERSION should have version "1.0.0"
