Feature: Where the stamp's version comes from

  A build that is not the release takes its version from the VERSION file and
  the latest release tag:

    no release tag yet        VERSION, no dev part: v0.1.0-gabc1234
    VERSION ahead of the tag  VERSION itself: v1.3.0-dev.5.gabc1234
    VERSION not ahead of it   the tag's next patch, with a warning

  A prefixed VERSION with no prefix in the configuration renders bare, with a
  warning and the fix that rewrites VERSION bare.

  Background:
    Given a clean git repository

  @new
  Scenario: With no release tag the stamp has no dev part
    Given a VERSION file with version "0.1.0"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator output version"
    Then the output should match pattern "^v0\.1\.0-g[0-9a-f]{7}$"

  @new
  Scenario: A dirty tree with no release tag adds the datetime and the dirty marker
    Given a VERSION file with version "0.1.0"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    And a file "scratch.txt" with content "untracked"
    When I run "versionator output version"
    Then the output should match pattern "^v0\.1\.0-g[0-9a-f]{7}\.\d{8}T\d{6}Z\+dirty$"

  @new
  Scenario: A tag that is not a version is no release tag
    Given a VERSION file with version "0.1.0"
    And I create a git tag "nightly"
    When I run "versionator output version"
    Then the output should match pattern "^0\.1\.0-g[0-9a-f]{7}$"

  @new
  Scenario: A VERSION ahead of the latest tag is its own target
    Given a VERSION file with version "1.2.3"
    And I create a git tag "v1.2.3"
    And a VERSION file with version "1.3.0"
    And I create 4 commits with message prefix "chore:"
    When I run "versionator output version"
    Then the output should match pattern "^1\.3\.0-dev\.5\.g[0-9a-f]{7}$"

  @new @assumed
  Scenario: A VERSION not ahead of the latest tag targets the tag's next patch and warns
    Given a VERSION file with version "1.2.3"
    And I create a git tag "v1.2.3"
    And I create 2 commits with message prefix "chore:"
    When I run "versionator output version"
    Then the output should match pattern "^1\.2\.4-dev\.2\.g[0-9a-f]{7}$"
    And the error output should contain "v1.2.3"

  @new @assumed
  Scenario: A prefixed VERSION with no configured prefix renders bare and offers the fix
    Given a VERSION file with prefix "v" and version "1.2.3"
    And I create a git tag "v1.2.3"
    When I run "versionator output version"
    Then the output should be "1.2.3"
    And the error output should contain "1.2.3"
    And the error output should contain "fix"

  # git.hash.short_length, 7 unless set; the old metadata.git.hashLength
  # migrates onto it, and VERSIONATOR_HASH_LENGTH is gone.
  @new @assumed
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

  @new @assumed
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
