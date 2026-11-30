Feature: Shell Completion Generation
  As a CLI user
  I want shell completion scripts
  So that I can tab-complete commands

  # changed: the script is clap's, whose function is _versionator, not cobra's __start_versionator
  @changed @assumed
  Scenario: Generate bash completion
    When I run "versionator support completion bash"
    Then the exit code should be 0
    And the output should contain "complete -F _versionator"
    And the output should contain "versionator"

  @parity
  Scenario: Generate zsh completion
    When I run "versionator support completion zsh"
    Then the exit code should be 0
    And the output should contain "#compdef versionator"

  @parity
  Scenario: Generate fish completion
    When I run "versionator support completion fish"
    Then the exit code should be 0
    And the output should contain "complete -c versionator"

  @parity
  Scenario: Generate powershell completion
    When I run "versionator support completion powershell"
    Then the exit code should be 0
    And the output should contain "Register-ArgumentCompleter"
    And the output should contain "versionator"

  @parity
  Scenario: Invalid shell returns error
    When I run "versionator support completion invalid"
    Then the exit code should not be 0

  @parity
  Scenario: No shell argument returns error
    When I run "versionator support completion"
    Then the exit code should not be 0
