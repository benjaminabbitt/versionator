Feature: CI/CD Output Formats
  As a CI/CD pipeline
  I want to export version variables in platform-specific formats
  So that I can use them in build and deployment steps

  Background:
    Given a clean git repository
    And a VERSION file with version "2.5.3"
    And a committed config file with:
      """
      schema_version: 1
      prefix: v
      """
    And I create a git tag "v2.5.3"

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: Shell format output
    When I run "versionator output ci --provider shell"
    Then the exit code should be 0
    And the output should contain 'export VERSION="v2.5.3"'
    And the output should contain 'export VERSION_MAJOR="2"'
    And the output should contain 'export VERSION_MINOR="5"'
    And the output should contain 'export VERSION_PATCH="3"'

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: GitLab CI format output
    When I run "versionator output ci --provider gitlab"
    Then the exit code should be 0
    And the output should contain "VERSION=v2.5.3"
    And the output should contain "VERSION_MAJOR=2"

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: Azure DevOps format output
    When I run "versionator output ci --provider azure"
    Then the exit code should be 0
    And the output should contain "##vso[task.setvariable variable=VERSION]v2.5.3"

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: Jenkins format output
    When I run "versionator output ci --provider jenkins"
    Then the exit code should be 0
    And the output should contain "VERSION=v2.5.3"

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: GitHub Actions format output
    When I run "versionator output ci --provider github"
    Then the exit code should be 0
    And the output should contain "VERSION=v2.5.3"

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: CircleCI format output
    When I run "versionator output ci --provider circleci"
    Then the exit code should be 0
    And the output should contain 'export VERSION="v2.5.3"'

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: Variable prefix
    When I run "versionator output ci --provider shell --prefix=MYAPP_"
    Then the exit code should be 0
    And the output should contain 'export MYAPP_VERSION="v2.5.3"'
    And the output should contain 'export MYAPP_VERSION_MAJOR="2"'

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: Output to file
    When I run "versionator output ci --provider shell --output=version.env"
    Then the exit code should be 0
    And the file "version.env" should exist
    And the file "version.env" should contain 'export VERSION="v2.5.3"'

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: CI includes git info
    When I run "versionator output ci --provider shell"
    Then the output should contain "GIT_SHA="
    And the output should contain "GIT_SHA_SHORT="
    And the output should contain "GIT_BRANCH="

  # changed: output ci --format=<provider> is --provider <name>
  @changed @readpath @writepath
  Scenario: CI includes build number
    When I create a commit with message "feat: new commit"
    And I run "versionator output ci --provider shell"
    Then the output should contain 'BUILD_NUMBER="1"'

  # changed: output ci --format=<provider> is --provider <name>; the VERSION file is bare, the prefix is config's
  @changed @readpath @writepath
  Scenario: CI with prerelease version
    Given a VERSION file with prefix "", version "2.5.3" and prerelease "alpha.1"
    And I commit the VERSION changes
    And I create a git tag "v2.5.3-alpha.1"
    When I run "versionator output ci --provider shell"
    Then the output should contain 'VERSION_PRERELEASE="alpha.1"'

  # changed: output ci --format=<provider> is --provider <name>; the VERSION file is bare, the prefix is config's
  @changed @readpath @writepath
  Scenario: CI with metadata version
    Given a VERSION file with prefix "", version "2.5.3" and metadata "build.42"
    And I commit the VERSION changes
    And I create a git tag "v2.5.3+build.42"
    When I run "versionator output ci --provider shell"
    Then the output should contain 'VERSION_METADATA="build.42"'

  # No --provider: the provider is read from the CI environment.
  @new @readpath @writepath
  Scenario: The provider is detected from the CI environment when omitted
    Given the environment variable "TF_BUILD" is "True"
    When I run "versionator output ci"
    Then the exit code should be 0
    And the output should contain "##vso[task.setvariable variable=VERSION]v2.5.3"
