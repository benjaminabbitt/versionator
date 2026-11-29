Feature: The Rust CLI's conventions

  The rewrite follows the suite's command-line conventions where the Go
  build did something else: --format json|text with json off a terminal,
  exit codes in blocks (0, 16-31 successes, 32-47 failures, 48-63 refusals),
  bump and set that never amend, and no init hook. These scenarios are
  written for the Rust binary; the Go build does not meet them.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"
    And I create a git tag "v1.0.0"

  # Go: bump amends the last commit with the VERSION change.
  @changed @writepath
  Scenario: bump leaves the last commit alone
    Given I create a commit with message "feat: add new feature"
    And I note the HEAD commit
    When I run "versionator bump"
    Then the VERSION should have version "1.1.0"
    And the HEAD commit should be unchanged

  # Go: set is not described as amending, bump is; neither amends here.
  @changed @writepath
  Scenario: set leaves the last commit alone
    Given I note the HEAD commit
    When I run "versionator set 2.0.0"
    Then the VERSION should have version "2.0.0"
    And the HEAD commit should be unchanged

  # Go: a plain answer on any stdout.
  @changed @assumed @readpath @writepath
  Scenario: Output is json when stdout is not a terminal
    Given the binary chooses its own format
    When I run "versionator output version"
    Then the exit code should be 0
    And the output should match pattern "(?s)^\{.*\"stamp\".*1\.0\.0.*\}$"

  @changed @assumed @readpath @writepath
  Scenario: --format text asks for the plain answer
    When I run "versionator --format text output version"
    Then the output should be "1.0.0"

  @changed @assumed @readpath @writepath
  Scenario: --format json asks for json
    When I run "versionator --format json output version"
    Then the output should match pattern "(?s)^\{.*1\.0\.0.*\}$"

  # Go: exit code 1 for any error.
  @changed
  Scenario: An unknown command is refused with 48
    When I run "versionator unknown"
    Then the exit code should be 48

  @changed @readpath @writepath
  Scenario: An unknown --format value is refused with 48
    When I run "versionator --format yaml output version"
    Then the exit code should be 48

  # Go: failure is exit code 1.
  @changed @assumed @writepath
  Scenario: A decrement below zero fails in the 32-47 block
    Given a VERSION file with version "0.0.0"
    When I run "versionator bump major decrement"
    Then the exit code should be between 32 and 47

  # Go: init hook installs a post-commit hook.
  @changed @writepath
  Scenario: There is no init hook
    When I run "versionator init hook"
    Then the exit code should be 48

  # Go: no such flag.
  @changed @assumed @readpath @writepath
  Scenario: --detailed-exitcode makes a success 16
    When I run "versionator --detailed-exitcode output version"
    Then the exit code should be 16

  # Go: set on a generated pre-release is refused unless --force.
  @changed
  Scenario: --force is gone: set is never gated
    When I run "versionator config prerelease set alpha --force"
    Then the exit code should be 48

  # Go: --prerelease[=template] renders a pre-release into one call.
  @changed @readpath @writepath
  Scenario: The per-call --prerelease option is gone
    When I run "versionator output version --prerelease alpha"
    Then the exit code should be 48

  @changed @readpath @writepath
  Scenario: The per-call --metadata option is gone
    When I run "versionator output version --metadata build.1"
    Then the exit code should be 48

  # The old keys migrate on read: the file is read, never refused, never
  # rewritten.
  @new @readpath @writepath
  Scenario: A configuration with the old stable and template keys is read
    Given a committed config file with:
      """
      prerelease:
        template: "dev"
        stable: false
      metadata:
        template: "build"
        stable: false
        git:
          hashLength: 12
      """
    When I run "versionator output version"
    Then the exit code should be 0
    And the output should match pattern "^1\.0\.1-dev\.1\.dev\+build$"
    And the error output should contain "old format"


  # Go: a name the template does not have renders as nothing.
  @changed @assumed @readpath @writepath
  Scenario: A template variable that does not exist is an error
    When I run "versionator output version -t '{{no_such_variable}}'"
    Then the exit code should be between 32 and 47

  # The Go names still render.
  @changed @assumed @readpath @writepath
  Scenario: An old variable name renders and is reported as deprecated
    When I run "versionator output version -t '{{MajorMinorPatch}}'"
    Then the exit code should be 0
    And the output should be "1.0.0"
    And the error output should contain "major_minor_patch"
