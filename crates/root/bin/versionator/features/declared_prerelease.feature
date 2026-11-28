Feature: A declared pre-release comes first

  The VERSION file holds the declared pre-release (1.3.0-rc.1). The stamp's
  identifiers come after it, so a build past the tag is v1.3.0-rc.1.gabc1234
  and a dirty one adds the datetime and the dirty marker. The version itself
  is not bumped to the next patch: it is already a pre-release of 1.3.0.

  The command that prints the stamp is `output stamp`, assumed.

  Background:
    Given a clean git repository
    And a VERSION file with prefix "", version "1.3.0" and prerelease "rc.1"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    And I create a git tag "v1.3.0-rc.1"

  @new @assumed
  Scenario: On the tag the stamp is the declared version
    When I run "versionator output stamp"
    Then the output should be "v1.3.0-rc.1"

  @new @assumed
  Scenario: Commits past the tag append the commit after the pre-release
    Given I create 3 commits with message prefix "chore:"
    When I run "versionator output stamp"
    Then the output should match pattern "^v1\.3\.0-rc\.1\.g[0-9a-f]{7}$"

  @new @assumed
  Scenario: A dirty tree appends the datetime and the dirty marker
    Given I create 3 commits with message prefix "chore:"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output stamp"
    Then the output should match pattern "^v1\.3\.0-rc\.1\.g[0-9a-f]{7}\.\d{8}T\d{6}\+dirty$"
