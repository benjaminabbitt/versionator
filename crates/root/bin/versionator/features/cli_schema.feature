Feature: CLI Schema Generation
  As an AI assistant or tooling developer
  I want machine-readable command documentation
  So that I can understand available CLI options

  @parity @assumed
  Scenario: Generate JSON schema
    When I run "versionator support schema"
    Then the exit code should be 0
    And the output should contain "\"name\": \"versionator\""
    And the output should contain "\"commands\":"
    And the output should contain "\"templateVariables\":"

  @parity @assumed
  Scenario: Schema includes version command
    When I run "versionator support schema"
    Then the exit code should be 0
    And the output should contain "\"name\": \"version\""

  # changed: the global flags are --format and --detailed-exitcode; --log-format is gone with the logger
  @changed @assumed
  Scenario: Schema includes global flags
    When I run "versionator support schema"
    Then the exit code should be 0
    And the output should contain "\"globalFlags\":"
    And the output should contain "\"format\""

  @parity @assumed
  Scenario: Schema includes subcommands
    When I run "versionator support schema"
    Then the exit code should be 0
    And the output should contain "\"subcommands\":"
    And the output should contain "\"name\": \"increment\""

  # changed: the variables are snake_case (the old names are aliases)
  @changed @assumed
  Scenario: Schema includes template variables
    When I run "versionator support schema"
    Then the exit code should be 0
    And the output should contain "\"versionComponents\":"
    And the output should contain "\"major\""
    And the output should contain "\"vcs\":"
    And the output should contain "\"short_hash\""

  @parity @assumed
  Scenario: Write schema to file
    When I run "versionator support schema --output schema.json"
    Then the exit code should be 0
    And the file "schema.json" should exist
    And the file "schema.json" should contain "\"name\": \"versionator\""
