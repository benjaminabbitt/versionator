Feature: Structured File Updates
  As a software developer
  I want versionator to update version fields in my project files
  So that all my manifest files stay in sync with the VERSION file

  Background:
    Given a clean git repository
    And a VERSION file with prefix "v" and version "1.0.0"
    And a committed file "README.md" with content "# My Project"

  @parity @writepath
  Scenario: Update package.json version on release
    Given a file "package.json" with content:
      """
      {
        "name": "myapp",
        "version": "0.0.1"
      }
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: package.json
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should be 0
    And a git tag "v1.0.0" should exist
    And the file "package.json" should contain "1.0.0"

  @parity @writepath
  Scenario: Update Cargo.toml version on release
    Given a file "Cargo.toml" with content:
      """
      [package]
      name = "myapp"
      version = "0.0.1"
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Cargo.toml
          path: package.version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should be 0
    And a git tag "v1.0.0" should exist
    And the file "Cargo.toml" should contain "1.0.0"

  @parity @writepath
  Scenario: Update Helm Chart.yaml version and appVersion
    Given a file "Chart.yaml" with content:
      """
      apiVersion: v2
      name: myapp
      version: 0.0.1
      appVersion: 0.0.1
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Chart.yaml
          path: version
          template: "{{MajorMinorPatch}}"
        - file: Chart.yaml
          path: appVersion
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should be 0
    And a git tag "v1.0.0" should exist
    And the file "Chart.yaml" should contain "version: 1.0.0"
    And the file "Chart.yaml" should contain "appVersion: 1.0.0"

  @parity @writepath
  Scenario: Update multiple files on release
    Given a file "package.json" with content:
      """
      {"version": "0.0.1"}
      """
    Given a file "Chart.yaml" with content:
      """
      version: 0.0.1
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: package.json
          path: version
          template: "{{MajorMinorPatch}}"
        - file: Chart.yaml
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should be 0
    And the file "package.json" should contain "1.0.0"
    And the file "Chart.yaml" should contain "1.0.0"
    And the output should contain "Updated 2 file(s)"

  @parity @writepath
  Scenario: Updated files are committed with VERSION
    Given a file "package.json" with content:
      """
      {"version": "0.0.1"}
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: package.json
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator bump patch increment"
    And I run "versionator release"
    Then the exit code should be 0
    And a git tag "v1.0.1" should exist
    And the output should contain "Committed:"
    And the output should contain "package.json"

  # note: first step And is Given (not every Gherkin parser takes And first)
  @parity @writepath
  Scenario: Release fails if update file not found
    Given a config file with:
      """
      prefix: v
      updates:
        - file: nonexistent.json
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator release"
    Then the exit code should not be 0
    And the output should contain "file not found"

  @parity @writepath
  Scenario: set keeps a Cargo workspace version in sync, byte for byte
    Given a file "Cargo.toml" with content:
      """
      [workspace]
      members = ["crates/*"]

      [workspace.dependencies]
      core-lib = { path = "crates/core-lib", version = "1.0.0" }

      [workspace.package]
      version = "1.0.0" # stamped
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Cargo.toml
          path: workspace.package.version
          template: "{{MajorMinorPatch}}{{PreReleaseWithDash}}"
      """
    When I run "versionator set 0.7.0-pre1"
    Then the exit code should be 0
    And the file "Cargo.toml" should contain 'version = "0.7.0-pre1" # stamped'
    And the file "Cargo.toml" should contain 'core-lib = { path = "crates/core-lib", version = "1.0.0" }'

  @parity @writepath
  Scenario: bump keeps a crate's package version in sync
    Given a file "Cargo.toml" with content:
      """
      [package]
      name = "app"
      version = "1.0.0"
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Cargo.toml
          path: package.version
          template: "{{MajorMinorPatch}}{{PreReleaseWithDash}}"
      """
    When I run "versionator bump minor increment"
    Then the exit code should be 0
    And the file "Cargo.toml" should contain 'version = "1.1.0"'

  @parity @writepath
  Scenario: A four-part version is refused for Cargo.toml
    Given a file "Cargo.toml" with content:
      """
      [package]
      name = "app"
      version = "1.0.0"
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Cargo.toml
          path: package.version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator set 1.2.3.4"
    Then the exit code should not be 0
    And the output should contain "not a valid Cargo version"
    And the VERSION should have version "1.0.0"
    And the file "Cargo.toml" should contain 'version = "1.0.0"'

  @parity @writepath
  Scenario: A Cargo.toml without the configured version key is an error
    Given a file "Cargo.toml" with content:
      """
      [package]
      name = "app"
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Cargo.toml
          path: package.version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator set 1.2.3"
    Then the exit code should not be 0
    And the output should contain "path not found in file: package.version"
    And the VERSION should have version "1.0.0"

  # Third-party files are edited where they stand: the rest of the text is
  # theirs and stays as it is.
  @new @writepath
  Scenario: A YAML file keeps its comments and layout when its version changes
    Given a file "Chart.yaml" with content:
      """
      # the chart
      apiVersion: v2
      name: myapp   # the name
      version: 0.0.1
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: Chart.yaml
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator set 3.1.0"
    Then the exit code should be 0
    And the file "Chart.yaml" should contain "# the chart"
    And the file "Chart.yaml" should contain "name: myapp   # the name"
    And the file "Chart.yaml" should contain "version: 3.1.0"

  # Every update is checked before anything is written, VERSION included.
  @new @writepath
  Scenario: One update that cannot be made leaves every file as it was
    Given a file "package.json" with content:
      """
      {"version": "0.0.1"}
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: package.json
          path: version
          template: "{{MajorMinorPatch}}"
        - file: nonexistent.json
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator bump minor increment"
    Then the exit code should not be 0
    And the VERSION should have version "1.0.0"
    And the file "package.json" should contain "0.0.1"

  @new @writepath @assumed
  Scenario: A format is named when the file's name does not say it
    Given a file "manifest" with content:
      """
      {"version": "0.0.1"}
      """
    And a config file with:
      """
      prefix: v
      updates:
        - file: manifest
          path: version
          template: "{{MajorMinorPatch}}"
          format: json
      """
    When I run "versionator set 2.0.0"
    Then the exit code should be 0
    And the file "manifest" should contain "2.0.0"

  @new @writepath @assumed
  Scenario: A file of no known format is refused with the fix
    Given a file "manifest" with content "x"
    And a config file with:
      """
      prefix: v
      updates:
        - file: manifest
          path: version
          template: "{{MajorMinorPatch}}"
      """
    When I run "versionator set 2.0.0"
    Then the exit code should be 48
    And the error output should contain "format"
    And the VERSION should have version "1.0.0"

