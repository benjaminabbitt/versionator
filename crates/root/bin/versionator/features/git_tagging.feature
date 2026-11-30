Feature: Git Release Creation
  As a software developer
  I want to create git tags and release branches from my semantic version
  So that I can mark releases in version control

  Background:
    Given a clean git repository
    And a VERSION file with prefix "v" and version "1.0.0"
    And a committed file "README.md" with content "# My Project"

  @parity @writepath
  Scenario: Create version tag and release branch
    When I run "versionator release"
    Then a git tag "v1.0.0" should exist
    And a git branch "release/v1.0.0" should exist
    And the exit code should be 0

  @parity @writepath
  Scenario: Create release after version increment with auto-commit
    When I run "versionator bump minor increment"
    And I run "versionator release"
    Then a git tag "v1.1.0" should exist
    And a git branch "release/v1.1.0" should exist
    And the output should contain "Committed VERSION file"

  @parity @writepath
  Scenario: Create release with prerelease
    Given a VERSION file with prefix "v", version "1.0.0" and prerelease "alpha"
    When I run "versionator release"
    Then a git tag "v1.0.0-alpha" should exist

  # Build metadata is deliberately absent from the tag: Go module versions
  # reject SemVer build metadata, so "v1.0.0+build.123" cannot be resolved as a
  # module version. The metadata still reaches the annotated tag message, and a
  # project that wants it in the tag can add {{MetadataWithPlus}} to its own
  # release tag template.
  @parity @writepath
  Scenario: Create release with metadata
    Given a VERSION file with prefix "v", version "1.0.0" and metadata "build.123"
    When I run "versionator release"
    Then a git tag "v1.0.0" should exist
    And the tag "v1.0.0" should have message "Release 1.0.0+build.123"

  # changed: release.createBranch: true|false is release.branch: create|none
  @changed @writepath
  Scenario: Metadata reaches the tag when the template asks for it
    Given a VERSION file with prefix "v", version "1.0.0" and metadata "build.123"
    And a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        tagTemplate: "{{Prefix}}{{MajorMinorPatch}}{{MetadataWithPlus}}"
      """
    When I run "versionator release"
    Then a git tag "v1.0.0+build.123" should exist

  # {{ModulePath}} is empty at the repository root, so one template serves both
  # a root module and a submodule. That is why it carries its own trailing
  # slash rather than the template supplying one.
  # changed: release.createBranch: true|false is release.branch: create|none
  @changed @writepath
  Scenario: Module path template tags a root module unchanged
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        tagTemplate: "{{ModulePath}}{{Prefix}}{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then a git tag "v1.0.0" should exist

  # changed: release.createBranch: true|false is release.branch: create|none
  @changed @writepath
  Scenario: Tag template with a literal component prefix
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        tagTemplate: "tools-{{Prefix}}{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then a git tag "tools-v1.0.0" should exist

  # changed: release.createBranch: true|false is release.branch: create|none
  @changed @writepath
  Scenario: Release message rendered from a template
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        messageTemplate: "chore(release): {{Tag}}"
      """
    When I run "versionator release"
    Then the tag "v1.0.0" should have message "chore(release): v1.0.0"

  # changed: release.createBranch: true|false is release.branch: create|none
  @changed @writepath
  Scenario: Release branch rendered from a template
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: create
        branchTemplate: "releases/{{MajorMinor}}"
      """
    When I run "versionator release"
    Then a git branch "releases/1.0" should exist

  # changed: release.createBranch: true|false is release.branch: create|none
  @changed @writepath
  Scenario: A tag template that renders an unusable name is rejected
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        tagTemplate: "release {{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should not be 0
    And the output should contain "invalid tag name"

  @parity @writepath
  Scenario: Release with custom message
    When I run "versionator release -m 'Release version 1.0.0'"
    Then a git tag "v1.0.0" should exist
    And the tag "v1.0.0" should have message "Release version 1.0.0"

  # Re-running release with the tag already at HEAD is the documented
  # "release then push" flow and must succeed rather than demand --force.
  @parity @writepath
  Scenario: Re-releasing the same commit is idempotent
    When I run "versionator release"
    And I run "versionator release"
    Then the exit code should be 0

  # A tag that exists at a DIFFERENT commit is still refused: silently moving
  # a published tag is what --force is for.
  @parity @writepath
  Scenario: Prevent retagging a different commit
    When I run "versionator release"
    And I create a commit with message "chore: another commit"
    And I run "versionator release"
    Then the exit code should not be 0
    And the output should contain "already exists"

  @parity @writepath
  Scenario: Tag points to correct commit
    When I run "versionator release"
    Then the tag "v1.0.0" should point to HEAD

  @parity @writepath
  Scenario: Multiple releases
    When I run "versionator release"
    And I run "versionator bump patch increment"
    And I run "versionator release"
    Then a git tag "v1.0.0" should exist
    And a git tag "v1.0.1" should exist

  @parity @writepath
  Scenario: Release without branch creation
    When I run "versionator release --no-branch"
    Then a git tag "v1.0.0" should exist
    And a git branch "release/v1.0.0" should not exist

  @parity @writepath
  Scenario: Fail release when other files are dirty
    Given an uncommitted file "dirty.txt" with content "dirty"
    When I run "versionator release"
    Then the exit code should not be 0
    And the output should contain "working directory is not clean"

  # release follows dirty.ignoreUntracked / --ignore-untracked
  @parity @writepath
  Scenario: By default an untracked file blocks a release
    Given a file "scratch.txt" with content "untracked"
    When I run "versionator release"
    Then the exit code should not be 0

  # changed: dirty.ignoreUntracked: true is dirty.counts: tracked
  @changed @writepath
  Scenario: dirty.ignoreUntracked lets an untracked-only tree release
    Given a config file with:
      """
      schema_version: 1
      prefix: v
      dirty:
        counts: tracked
      """
    And I run "git add .versionator.yaml"
    And I run "git commit -q -m config"
    And a file "scratch.txt" with content "untracked"
    When I run "versionator release"
    Then the exit code should be 0
    And a git tag "v1.0.0" should exist

  # note: --ignore-untracked kept as the Go flag name (assumed)
  @parity @assumed @writepath
  Scenario: --ignore-untracked lets an untracked-only tree release
    Given a file "scratch.txt" with content "untracked"
    When I run "versionator --ignore-untracked release"
    Then the exit code should be 0
    And a git tag "v1.0.0" should exist

  # note: --ignore-untracked kept as the Go flag name (assumed)
  @parity @assumed @writepath
  Scenario: A modified tracked file still blocks a release under --ignore-untracked
    Given a file "README.md" with content "# changed"
    When I run "versionator --ignore-untracked release"
    Then the exit code should not be 0

  # release push: the tag and the branch go to the remote in one atomic push.
  @new @writepath @assumed
  Scenario: Release push sends the tag and the branch to the remote
    Given a bare remote "origin"
    When I run "versionator release push"
    Then the exit code should be 0
    And the remote should have the tag "v1.0.0"
    And the remote should have the branch "release/v1.0.0"

  @new @writepath @assumed
  Scenario: Release push without a branch sends only the tag
    Given a bare remote "origin"
    When I run "versionator release push --no-branch"
    Then the exit code should be 0
    And the remote should have the tag "v1.0.0"

  @new @writepath @assumed
  Scenario: A refused push leaves no tag behind, here or there
    When I run "versionator release push --remote nowhere"
    Then the exit code should not be 0
    And a git tag "v1.0.0" should not exist
    And a git branch "release/v1.0.0" should not exist

  # A name that git would read as an option is refused as a name, before
  # anything is written.
  @new @writepath @assumed
  Scenario: A tag name that looks like an option is refused
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        tagTemplate: "--delete-{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should be 48
    And the output should contain "invalid tag name"
    And a git tag "--delete-1.0.0" should not exist

  # A release needs a version past the latest tag.
  @new @writepath @assumed
  Scenario: A version not past the latest tag is not released
    Given I create a git tag "v2.0.0"
    And I create a commit with message "chore: later"
    When I run "versionator release"
    Then the exit code should be 48
    And the output should contain "not past the latest tag"
    And a git tag "v1.0.0" should not exist

  # The built-in templates use the current names: nothing to be told about.
  @new @writepath
  Scenario: A release on the built-in templates prints no deprecation warning
    Given a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    When I run "versionator release"
    Then the exit code should be 0
    And the error output should not contain "deprecated"
    And the error output should not contain "template variable"
    And a git tag "v1.0.0" should exist

  # A user's own old names still render, and are said.
  @changed @writepath
  Scenario: A release template with the old names still works and warns
    Given a committed config file with:
      """
      schema_version: 1
      release:
        branch: none
        tagTemplate: "{{Prefix}}{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should be 0
    And the error output should contain "deprecated"
    And a git tag "v1.0.0" should exist
