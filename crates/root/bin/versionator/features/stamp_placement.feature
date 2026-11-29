Feature: Where the stamp's version comes from

  A build that is not the release takes its version from the VERSION file and
  the latest release tag, and counts commits as dev.<count>:

    no release tag yet        VERSION, counting from the root commit:
                              v0.1.0-dev.42+gabc1234
    VERSION ahead of the tag  VERSION itself: v1.3.0-dev.5+gabc1234
    VERSION equal to the tag  the tag's next patch (the normal case just after
                              a release)
    VERSION behind the tag    the tag's next patch, with a warning

  A prefixed VERSION with no prefix in the configuration renders bare, with a
  warning and the fix that rewrites VERSION bare.

  Background:
    Given a clean git repository

  @new @readpath @writepath
  Scenario: With no release tag the commits are counted from the root commit
    Given a VERSION file with version "0.1.0"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator output version"
    Then the output should match pattern "^v0\.1\.0-dev\.\d+\+g[0-9a-f]{7}$"

  @new @readpath @writepath
  Scenario: A dirty tree with no release tag adds the datetime to the metadata
    Given a VERSION file with version "0.1.0"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v0\.1\.0-dev\.\d+\+g[0-9a-f]{7}\.\d{8}T\d{6}Z$"

  @new @readpath @writepath
  Scenario: A tag that is not a version is no release tag
    Given a VERSION file with version "0.1.0"
    And I create a git tag "nightly"
    When I run "versionator output version"
    Then the output should match pattern "^0\.1\.0-dev\.\d+\+g[0-9a-f]{7}$"

  @new @readpath @writepath
  Scenario: A VERSION ahead of the latest tag is its own target
    Given a VERSION file with version "1.2.3"
    And I create a git tag "v1.2.3"
    And a VERSION file with version "1.3.0"
    And I create 4 commits with message prefix "chore:"
    When I run "versionator output version"
    Then the output should match pattern "^1\.3\.0-dev\.5\+g[0-9a-f]{7}$"

  @new @readpath @writepath
  Scenario: A VERSION equal to the latest tag targets the tag's next patch without a warning
    Given a VERSION file with version "1.2.3"
    And I create a git tag "v1.2.3"
    And I create 2 commits with message prefix "chore:"
    When I run "versionator output version"
    Then the output should match pattern "^1\.2\.4-dev\.2\+g[0-9a-f]{7}$"
    And the error output should be empty

  @new @assumed @readpath @writepath
  Scenario: A VERSION behind the latest tag targets the tag's next patch and warns
    Given a VERSION file with version "1.2.3"
    And I create a git tag "v1.2.3"
    And a VERSION file with version "1.2.0"
    And I create a commit with message "chore: later"
    When I run "versionator output version"
    Then the output should match pattern "^1\.2\.4-dev\.2\+g[0-9a-f]{7}$"
    And the error output should contain "v1.2.3"

  @new @assumed @readpath @writepath
  Scenario: A prefixed VERSION with no configured prefix renders bare and offers the fix
    Given a VERSION file with prefix "v" and version "1.2.3"
    And I create a git tag "v1.2.3"
    When I run "versionator output version"
    Then the output should be "1.2.3"
    And the error output should contain "1.2.3"
    And the error output should contain "fix"

  # git.hash.short_length, 7 unless set; the old metadata.git.hashLength
  # migrates onto it, and VERSIONATOR_HASH_LENGTH is gone.
  @new @assumed @readpath @writepath
  Scenario: The short hash length is configurable
    Given a VERSION file with version "1.2.3"
    And a config file with:
      """
      schema_version: 1
      git:
        hash:
          short_length: 10
      """
    When I run "versionator output version -t '{{short_hash}}'"
    Then the output should match pattern "^[0-9a-f]{10}$"

  @new @assumed @readpath @writepath
  Scenario: The old hashLength key migrates onto it
    Given a VERSION file with version "1.2.3"
    And a config file with:
      """
      metadata:
        git:
          hashLength: 9
      """
    When I run "versionator output version -t '{{short_hash}}'"
    Then the output should match pattern "^[0-9a-f]{9}$"
