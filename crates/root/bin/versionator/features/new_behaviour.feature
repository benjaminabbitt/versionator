Feature: The stamp a build carries

  A build's version is a stamp, a function of where HEAD is. On a version tag
  with a clean tree it is that tag. Past a tag it is the next patch with a
  dev pre-release counting the commits and naming the commit, and a dirty
  tree adds a timestamp, so two builds of one commit never claim to be one
  artifact: v1.2.3, v1.2.4-dev.5.gabc1234, v1.2.4-dev.5.gabc1234.20261128T143000.

  The command that prints the stamp is not settled; `output stamp` is
  assumed. The scenarios stand for the stamp's shapes, not for the command.

  Background:
    Given a clean git repository
    And a VERSION file with prefix "v" and version "1.2.3"
    And I create a git tag "v1.2.3"

  @new @assumed @undecided
  Scenario: HEAD on a version tag stamps as that tag
    When I run "versionator output stamp"
    Then the exit code should be 0
    And the output should be "v1.2.3"

  @new @assumed @undecided
  Scenario: Commits past the tag stamp as the next patch, dev, with the count and the commit
    Given I create 5 commits with message prefix "chore:"
    When I run "versionator output stamp"
    Then the output should match pattern "^v1\.2\.4-dev\.5\.g[0-9a-f]{7}$"

  @new @assumed @undecided
  Scenario: A dirty tree adds a timestamp
    Given I create 5 commits with message prefix "chore:"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output stamp"
    Then the output should match pattern "^v1\.2\.4-dev\.5\.g[0-9a-f]{7}\.\d{8}T\d{6}$"

  @new @assumed @undecided
  Scenario: A tag that is not a version is not the tag the stamp counts from
    Given I create 2 commits with message prefix "chore:"
    And I create a git tag "deploy-1"
    When I run "versionator output stamp"
    Then the output should match pattern "^v1\.2\.4-dev\.2\.g[0-9a-f]{7}$"

  @new
  Scenario: bump on a tagged HEAD has nothing to bump
    When I run "versionator bump"
    Then the exit code should be 0
    And the VERSION should have version "1.2.3"

  @new
  Scenario: An annotated version tag at HEAD counts as the tag
    Given I create an annotated git tag "v1.2.4"
    When I run "versionator output stamp"
    Then the output should be "v1.2.4"
