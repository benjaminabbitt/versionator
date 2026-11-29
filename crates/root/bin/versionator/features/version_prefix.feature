Feature: The prefix is not the VERSION file's

  The VERSION file holds bare SemVer. The prefix comes only from the
  configuration or a template. A prefixed VERSION (v1.2.3, V1.2.3) is still
  read, with a warning and a fix that rewrites it bare, and a prefix in the
  configuration on top of it never doubles: v1.2.3, never vv1.2.3.

  Background:
    Given a clean git repository

  @new @readpath @writepath
  Scenario: A prefixed VERSION with the prefix in config renders it once
    Given a VERSION file with prefix "v" and version "1.2.3"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator output version -t '{{Prefix}}{{MajorMinorPatch}}'"
    Then the output should be "v1.2.3"

  @new @assumed @readpath @writepath
  Scenario: A prefixed VERSION is read with a warning and a fix
    Given a VERSION file with prefix "v" and version "1.2.3"
    When I run "versionator output version"
    Then the exit code should be 0
    And the error output should contain "VERSION"
    And the error output should contain "fix"

  @new @readpath @writepath
  Scenario: A bare VERSION is read without a warning
    Given a VERSION file with version "1.2.3"
    When I run "versionator output version"
    Then the exit code should be 0
    And the error output should be empty

  @new @readpath @writepath
  Scenario: The prefix in config is applied to a bare VERSION
    Given a VERSION file with version "1.2.3"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator output version -t '{{Prefix}}{{MajorMinorPatch}}'"
    Then the output should be "v1.2.3"
