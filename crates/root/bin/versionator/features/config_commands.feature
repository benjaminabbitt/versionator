Feature: The configuration, edited by its commands

  Every `config` command that changes .versionator.yaml edits the file where
  it stands: the comments and the keys it does not name stay. A file of the
  Go program (no schema_version) is written back as schema 1.

  Background:
    Given a clean git repository
    And a VERSION file with version "1.0.0"

  @new @assumed @writepath
  Scenario: A commented Go-era file keeps its comments when a command rewrites it
    Given a config file with:
      """
      # versionator, as the Go program wrote it
      prefix: v # the tag prefix
      metadata:
        git:
          hashLength: 9 # a longer hash
      custom:
        Env: dev # where it runs
      """
    When I run "versionator config custom set Region eu"
    Then the exit code should be 0
    And the file ".versionator.yaml" should contain "# versionator, as the Go program wrote it"
    And the file ".versionator.yaml" should contain "prefix: v # the tag prefix"
    And the file ".versionator.yaml" should contain "Env: dev # where it runs"
    And the file ".versionator.yaml" should contain "Region: eu"
    And the file ".versionator.yaml" should contain "schema_version: 1"
    And the file ".versionator.yaml" should not contain "hashLength"
    And the file ".versionator.yaml" should contain "short_length"

  @new @assumed @writepath
  Scenario: A command that migrates says so
    Given a config file with:
      """
      prefix: v
      """
    When I run "versionator config prefix status"
    Then the exit code should be 0
    When I run "versionator config prefix set V"
    Then the output should contain "schema version 1"

  @new @assumed @writepath
  Scenario: A value the configuration refuses writes nothing
    Given a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator config dirty set none"
    Then the exit code should be 48
    And the file ".versionator.yaml" should not contain "none"

  @new @assumed @writepath
  Scenario: Only v and V are prefixes
    When I run "versionator config prefix set release-"
    Then the exit code should be 48
    And the file ".versionator.yaml" should not exist

  @new @assumed @writepath
  Scenario: dirty.counts is set and shown
    When I run "versionator config dirty set tracked"
    And I run "versionator config dirty status"
    Then the output should contain "tracked"
    And the file ".versionator.yaml" should contain "counts: tracked"

  @new @assumed @writepath
  Scenario: release.branch none stops the release branch
    Given a committed file "README.md" with content "# x"
    And I run "versionator config release branch none"
    And I run "versionator release"
    Then a git tag "v1.0.0" should exist
    And a git branch "release/v1.0.0" should not exist

  @new @assumed @writepath
  Scenario: A release template is set and used
    Given a committed file "README.md" with content "# x"
    And I run "versionator config release set tag-template rel-{{MajorMinorPatch}}"
    And I run "versionator release --no-branch"
    Then a git tag "rel-1.0.0" should exist

  @new @assumed @writepath
  Scenario: Stamp rules are listed, added, removed and reset
    When I run "versionator config stamp list"
    Then the output should contain "metadata 1: off-tag -> g{short_hash}"
    When I run "versionator config stamp add metadata --when clean --value ci"
    And I run "versionator config stamp list"
    Then the output should contain "metadata 4: clean -> ci"
    When I run "versionator config stamp remove metadata 4"
    And I run "versionator config stamp list"
    Then the output should not contain "-> ci"
    When I run "versionator config stamp reset metadata"
    Then the file ".versionator.yaml" should not contain "metadata"

  @new @assumed @writepath
  Scenario: A stamp rule written by a command is a rule of the stamp
    Given I create a git tag "v1.0.0"
    And I run "versionator config stamp add prerelease --when dirty --value wip"
    And a file "scratch.txt" with content "x"
    When I run "versionator output version"
    Then the output should match pattern "^1\.0\.1-dev\.\d+\.wip\+"

  @new @assumed @writepath
  Scenario: Updates are listed, added and removed, and set writes them
    Given a file "package.json" with content:
      """
      {"version": "0.0.1"}
      """
    When I run "versionator config updates add --file package.json --path version --template {{MajorMinorPatch}}"
    And I run "versionator config updates list"
    Then the output should contain "1: package.json version = {{MajorMinorPatch}}"
    When I run "versionator set 2.0.0"
    Then the file "package.json" should contain "2.0.0"
    When I run "versionator config updates remove 1"
    And I run "versionator config updates list"
    Then the output should not contain "package.json"

  @new @assumed @writepath
  Scenario: An update in a format the tool does not edit is refused
    When I run "versionator config updates add --file a --path p --template t --file-format xml"
    Then the exit code should be 48

  @new @assumed @writepath
  Scenario: The configuration's JSON Schema is printed
    When I run "versionator support schema --config"
    Then the exit code should be 0
    And the output should contain "\"schema_version\""
    And the output should contain "\"$schema\""
