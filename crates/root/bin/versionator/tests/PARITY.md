# Parity checklist

The Go build's acceptance suite is the Rust rewrite's behavioural checklist.
Its 15 feature files (`tests/acceptance/features`, 199 scenarios once the
emit outline's 16 examples are counted) are copied to `../features/`, tagged,
and run by this crate's harness (`acceptance.rs`) against any versionator
binary. Without this, the rewrite would be checked against its own idea of
the old behaviour.

## Running it

| What | How |
|---|---|
| The workspace gate | `just rust-test` runs the `@smoke` scenarios against `versionator-rs`; the checklist is not part of it, so the gate stays green while the crates are empty. |
| The harness against the Go build | `just rust-parity-go` builds `bin/versionator` with the root justfile, requires every `@parity` scenario to pass and every `@bugfix` scenario to fail in an assertion. |
| How far the rewrite is | `just rust-parity-rs` runs every scenario against `versionator-rs`, counts them (`target/parity/rs.tsv`) and never fails. |

The harness reads its settings from the environment (`tests/acceptance/settings.rs`):
`VERSIONATOR_TEST_BINARY` (the binary; default: the cargo-built `versionator-rs`),
`VERSIONATOR_TEST_TAGS` (a tag expression; default `@smoke`),
`VERSIONATOR_TEST_EXPECT` (`pass`, `fail` or `report`),
`VERSIONATOR_TEST_FORMAT` (`text` or `json`: put `--format <it>` before every
`versionator` call, so scenarios written once also run against a binary that
answers json off a terminal) and `VERSIONATOR_TEST_REPORT` (a file for each
scenario's end).

## Tags

| Tag | Meaning | Scenarios |
|---|---|---|
| `@parity` | Same behaviour as the Go build; passes against it. | 154 |
| `@changed` | The new CLI form; the Rust expectation is written, the Go build does not meet it. | 55 (45 rewritten from Go, 10 written new) |
| `@bugfix` | One of the five known Go bugs; expected to fail against the Go build. | 5 |
| `@new` | Behaviour the Go build does not have. | 6 |
| `@smoke` | The harness's own check that it is wired to a binary. | 1 |
| `@assumed` | The new form is assumed (the Go name kept, or a value word guessed); see the mapping table. | 56 |
| `@undecided` | The form depends on a decision not yet made (the stamp's command, the CI provider flag). | 17 |
| `@slow` | Slow in the Go suite; kept. | 1 |

Go scenarios: 154 ported, 45 changed, 0 dropped. Seven Go scenarios never ran
in the Go suite: a step's quoted text held escaped quotes (`the output should
contain "\"name\": ..."`) or a step was never defined (`an uncommitted file`),
and godog's non-strict mode reports such a scenario as undefined and passes.
The harness's step patterns take text to the last quote and it defines the
missing step, so those seven run: six pass against the Go build as `@parity`,
and the seventh (the schema's global flags) is `@changed`.

## Command mapping

`settled` is in the plan; `assumed` is this checklist's guess, kept where the
plan does not say, and `@assumed` marks the scenarios that use it. Nothing
below is implemented yet.

| Go | Rust | |
|---|---|---|
| `--format` only on `output ci` (`shell`, `github`, ...) | global `--format json\|text`, json when stdout is not a terminal | settled |
| `output ci --format=<provider>` | the provider's spelling is open: `--format` now means json or text | undecided; scenarios keep the Go text, tagged `@undecided` |
| exit code 1 for any error | 0; 16-31 successes with `--detailed-exitcode`; 32-47 failures; 48-63 refusals (usage errors are 48) | settled |
| `dirty.ignoreUntracked: true` | `dirty.counts: tracked` (`all` is the default) | settled |
| `release.createBranch: true\|false` | `release.branch: create\|none` | settled |
| `prerelease.stable` / `metadata.stable`: `true\|false` | `prerelease.source` / `metadata.source` | key settled; values `file` (the VERSION file holds it) and `template` assumed |
| `config prerelease stable [true\|false]` (and `metadata`) | `config prerelease source [file\|template]` | assumed |
| `config prerelease status` prints `Stable: true` | prints `Source: file` | assumed |
| `set prerelease ... ` refusal names `stable: false` | names `source: template` | assumed |
| config files carry no version | `schema_version: 1` | settled |
| `--ignore-untracked` | unchanged | assumed |
| `--log-format` | gone with the logger; `support schema` lists `format` and `detailed-exitcode` as global flags | assumed |
| `bump` amends the last commit; `bump --no-amend` | `bump` never amends; `--no-amend` is gone | settled (the flag's removal assumed) |
| `set` | never amends | settled |
| `bump` counts from the last tag of any name; adds to the VERSION file | counts from the last version tag; computes from it, so a second run changes nothing | settled (`@bugfix`) |
| `release --force` fails when the tag exists | moves the tag to HEAD | settled (`@bugfix`) |
| `output version -t` leaves pre-release and metadata out | renders what `output emit -t` renders | settled (`@bugfix`) |
| config edits rewrite the file, dropping comments | edits keep comments | settled (`@bugfix`) |
| `init hook [--uninstall]` | no init hook; the word is refused (48) | settled |
| no stamp | `output stamp`: `v1.2.3` on a tag; `v1.2.4-dev.5.gabc1234`; a dirty tree appends `.YYYYMMDDTHHMMSS` | shape settled; the command is assumed |
| `output version\|emit`, `config custom\|vars\|prefix`, `init`, `support schema\|completion`, `release`, `bump` and its levels | unchanged | assumed |

Output wording (`not clean`, `already exists`, `unsupported`, `Would bump`) is
carried over as written: Rust messages come from Fluent catalogs and the
scenarios say what they must still contain.

## Go scenarios

| Feature | Scenario | Tags | Status | Note |
|---|---|---|---|---|
| bump_command.feature | Bump minor version from feat: commit | @parity | ported | |
| bump_command.feature | Bump patch version from fix: commit | @parity | ported | |
| bump_command.feature | Bump major version from breaking change | @parity | ported | |
| bump_command.feature | Bump with +semver:major marker | @parity | ported | |
| bump_command.feature | Bump with +semver:minor marker | @parity | ported | |
| bump_command.feature | Bump with +semver:patch marker | @parity | ported | |
| bump_command.feature | Skip bump with +semver:skip | @parity | ported | |
| bump_command.feature | Highest level wins with multiple commits | @parity | ported | |
| bump_command.feature | No bump for non-semantic commits | @parity | ported | |
| bump_command.feature | Dry run shows what would happen | @parity | ported | |
| bump_command.feature | Bump respects semver-only mode | @parity | ported | |
| bump_command.feature | Bump respects conventional-only mode | @parity | ported | |
| ci_command.feature | Shell format output | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | GitLab CI format output | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | Azure DevOps format output | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | Jenkins format output | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | GitHub Actions format output | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | CircleCI format output | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | Variable prefix | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | Output to file | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | CI includes git info | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | CI includes build number | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | CI with prerelease version | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| ci_command.feature | CI with metadata version | @parity @undecided | ported | kept as written: the Go flag --format=<provider> collides with the global --format json\|text; the new spelling is undecided |
| cli_schema.feature | Generate JSON schema | @parity @assumed | ported | |
| cli_schema.feature | Schema includes version command | @parity @assumed | ported | |
| cli_schema.feature | Schema includes global flags | @changed @assumed | changed | the global flags are --format and --detailed-exitcode; --log-format is gone with the logger |
| cli_schema.feature | Schema includes subcommands | @parity @assumed | ported | |
| cli_schema.feature | Schema includes template variables | @parity @assumed | ported | |
| cli_schema.feature | Write schema to file | @parity @assumed | ported | |
| custom_config.feature | Set custom variable | @parity | ported | |
| custom_config.feature | Get custom variable | @parity | ported | |
| custom_config.feature | List custom variables | @parity | ported | |
| custom_config.feature | Delete custom variable | @parity | ported | |
| custom_config.feature | Use custom variable in template | @parity | ported | |
| custom_config.feature | Override custom variable with --set flag | @parity | ported | |
| custom_config.feature | Multiple --set flags | @parity | ported | |
| custom_config.feature | Init with force overwrites VERSION file | @parity | ported | |
| custom_config.feature | Init with config creates config file | @parity | ported | |
| custom_config.feature | Show template variables | @parity | ported | |
| custom_config.feature | Vars shows VCS info | @parity | ported | |
| custom_config.feature | Vars shows build timestamps | @parity | ported | |
| dirty_tracking.feature | By default an untracked file makes the tree dirty | @parity | ported | |
| dirty_tracking.feature | dirty.ignoreUntracked leaves untracked files out | @changed | changed | dirty.ignoreUntracked: true is dirty.counts: tracked |
| dirty_tracking.feature | --ignore-untracked leaves untracked files out without config | @parity @assumed | ported | --ignore-untracked kept as the Go flag name (assumed) |
| dirty_tracking.feature | A modified tracked file is still dirty | @parity @assumed | ported | --ignore-untracked kept as the Go flag name (assumed) |
| dirty_tracking.feature | A staged file is still dirty | @parity @assumed | ported | --ignore-untracked kept as the Go flag name (assumed) |
| error_handling.feature | Unknown command | @parity | ported | |
| error_handling.feature | Invalid emit format | @parity | ported | |
| error_handling.feature | Missing required argument for custom get | @parity | ported | |
| error_handling.feature | Decrement major below zero | @parity | ported | |
| error_handling.feature | Decrement minor below zero | @parity | ported | |
| error_handling.feature | Decrement patch below zero | @parity | ported | |
| error_handling.feature | Release command outside git repository | @parity | ported | |
| error_handling.feature | Release with dirty working directory (other files dirty) | @parity | ported | |
| error_handling.feature | Get nonexistent custom variable | @parity | ported | |
| error_handling.feature | Delete custom variable is idempotent | @parity | ported | |
| error_handling.feature | Invalid template syntax | @parity | ported | |
| error_handling.feature | Template file not found | @parity | ported | |
| error_handling.feature | Invalid completion shell | @parity | ported | |
| error_handling.feature | Missing completion argument | @parity | ported | |
| file_updates.feature | Update package.json version on release | @parity | ported | |
| file_updates.feature | Update Cargo.toml version on release | @parity | ported | |
| file_updates.feature | Update Helm Chart.yaml version and appVersion | @parity | ported | |
| file_updates.feature | Update multiple files on release | @parity | ported | |
| file_updates.feature | Updated files are committed with VERSION | @parity | ported | |
| file_updates.feature | Release fails if update file not found | @parity | ported | first step And is Given (not every Gherkin parser takes And first) |
| file_updates.feature | set keeps a Cargo workspace version in sync, byte for byte | @parity | ported | |
| file_updates.feature | bump keeps a crate's package version in sync | @parity | ported | |
| file_updates.feature | A four-part version is refused for Cargo.toml | @parity | ported | |
| file_updates.feature | A Cargo.toml without the configured version key is an error | @parity | ported | |
| git_tagging.feature | Create version tag and release branch | @parity | ported | |
| git_tagging.feature | Create release after version increment with auto-commit | @parity | ported | |
| git_tagging.feature | Create release with prerelease | @parity | ported | |
| git_tagging.feature | Create release with metadata | @parity | ported | |
| git_tagging.feature | Metadata reaches the tag when the template asks for it | @changed | changed | release.createBranch: true\|false is release.branch: create\|none |
| git_tagging.feature | Module path template tags a root module unchanged | @changed | changed | release.createBranch: true\|false is release.branch: create\|none |
| git_tagging.feature | Tag template with a literal component prefix | @changed | changed | release.createBranch: true\|false is release.branch: create\|none |
| git_tagging.feature | Release message rendered from a template | @changed | changed | release.createBranch: true\|false is release.branch: create\|none |
| git_tagging.feature | Release branch rendered from a template | @changed | changed | release.createBranch: true\|false is release.branch: create\|none |
| git_tagging.feature | A tag template that renders an unusable name is rejected | @changed | changed | release.createBranch: true\|false is release.branch: create\|none |
| git_tagging.feature | Release with custom message | @parity | ported | |
| git_tagging.feature | Re-releasing the same commit is idempotent | @parity | ported | |
| git_tagging.feature | Prevent retagging a different commit | @parity | ported | |
| git_tagging.feature | Tag points to correct commit | @parity | ported | |
| git_tagging.feature | Multiple releases | @parity | ported | |
| git_tagging.feature | Release without branch creation | @parity | ported | |
| git_tagging.feature | Fail release when other files are dirty | @parity | ported | |
| git_tagging.feature | By default an untracked file blocks a release | @parity | ported | |
| git_tagging.feature | dirty.ignoreUntracked lets an untracked-only tree release | @changed | changed | dirty.ignoreUntracked: true is dirty.counts: tracked |
| git_tagging.feature | --ignore-untracked lets an untracked-only tree release | @parity @assumed | ported | --ignore-untracked kept as the Go flag name (assumed) |
| git_tagging.feature | A modified tracked file still blocks a release under --ignore-untracked | @parity @assumed | ported | --ignore-untracked kept as the Go flag name (assumed) |
| integration.feature | Complete release workflow | @parity | ported | |
| integration.feature | Version injection for Python project | @parity | ported | |
| integration.feature | Version injection for Go project | @parity | ported | |
| integration.feature | Pre-release workflow | @parity | ported | |
| integration.feature | Build metadata workflow | @parity | ported | |
| integration.feature | Configuration file usage | @parity | ported | |
| integration.feature | Custom variables in template | @parity | ported | |
| integration.feature | Override custom variables via CLI | @parity | ported | |
| integration.feature | Multi-commit release cycle | @parity @slow | ported | |
| prerelease_metadata.feature | Set prerelease when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Clear prerelease when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Prerelease status shows stable mode | @changed @assumed | changed | status reports Source, not Stable |
| prerelease_metadata.feature | Prerelease status shows dynamic mode | @changed @assumed | changed | status reports Source, not Stable |
| prerelease_metadata.feature | Set prerelease template | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Set metadata when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Clear metadata when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Metadata status shows stable mode | @changed @assumed | changed | status reports Source, not Stable |
| prerelease_metadata.feature | Metadata status shows dynamic mode | @changed @assumed | changed | status reports Source, not Stable |
| prerelease_metadata.feature | Set metadata template when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Full SemVer with prerelease and metadata | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Prerelease with dots separator | @changed @assumed | changed | stable: true\|false is source: file\|template |
| prerelease_metadata.feature | Metadata with dots separator | @changed @assumed | changed | stable: true\|false is source: file\|template |
| shell_completion.feature | Generate bash completion | @parity | ported | |
| shell_completion.feature | Generate zsh completion | @parity | ported | |
| shell_completion.feature | Generate fish completion | @parity | ported | |
| shell_completion.feature | Generate powershell completion | @parity | ported | |
| shell_completion.feature | Invalid shell returns error | @parity | ported | |
| shell_completion.feature | No shell argument returns error | @parity | ported | |
| stability.feature | Default stability is false for both prerelease and metadata | @changed @assumed | changed | the default source is the template; read with config <kind> source |
| stability.feature | Default templates are applied when stable is false | @changed @assumed @undecided | changed | stable: true\|false is source: file\|template |
| stability.feature | Set prerelease stability to true | @changed @assumed | changed | config <kind> source file replaces config <kind> stable true |
| stability.feature | Set metadata stability to true | @changed @assumed | changed | config <kind> source file replaces config <kind> stable true |
| stability.feature | Set prerelease succeeds when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Set prerelease fails when stable is false | @changed @assumed | changed | the refusal names the key: source |
| stability.feature | Set prerelease with force sets template when stable is false | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Set metadata succeeds when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Set metadata fails when stable is false | @changed @assumed | changed | the refusal names the key: source |
| stability.feature | Set metadata with force sets template when stable is false | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Clear prerelease succeeds when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Clear prerelease fails when stable is false | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Emit uses templates when stable is false | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Emit uses VERSION file when stable is true | @changed @assumed | changed | stable: true\|false is source: file\|template |
| stability.feature | Mixed stability - prerelease stable, metadata dynamic | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_discovery.feature | Find VERSION file in current directory | @parity | ported | |
| version_discovery.feature | Find VERSION file in parent directory | @parity | ported | |
| version_discovery.feature | Find VERSION file in grandparent directory | @parity | ported | |
| version_discovery.feature | Nested project has its own VERSION file | @parity | ported | |
| version_discovery.feature | Parent VERSION unchanged when subproject has its own | @parity | ported | |
| version_discovery.feature | Increment version in nested project | @parity | ported | |
| version_discovery.feature | Parent version unaffected by nested increment | @parity | ported | |
| version_discovery.feature | Create VERSION in current directory when not found | @parity | ported | first step And is Given (not every Gherkin parser takes And first) |
| version_discovery.feature | Multiple levels of nested projects | @parity | ported | |
| version_discovery.feature | Walk up finds closest VERSION in middle level | @parity | ported | |
| version_emission.feature | Emit Python format | @parity | ported | |
| version_emission.feature | Emit JSON format | @parity | ported | |
| version_emission.feature | Emit Go format | @parity | ported | |
| version_emission.feature | Emit to file | @parity | ported | |
| version_emission.feature | Emit with prerelease template | @parity | ported | |
| version_emission.feature | Emit with metadata template | @parity | ported | |
| version_emission.feature | Emit custom template | @parity | ported | |
| version_emission.feature | Emit dump template | @parity | ported | |
| version_emission.feature | Emit dump to file | @parity | ported | |
| version_emission.feature | Emit with template file | @parity | ported | |
| version_emission.feature | Emit all supported formats (16 examples) | @parity | ported | |
| version_management.feature | Display current version | @parity | ported | |
| version_management.feature | Display version with prefix | @parity | ported | |
| version_management.feature | Increment major version | @parity | ported | |
| version_management.feature | Increment minor version | @parity | ported | |
| version_management.feature | Increment patch version | @parity | ported | |
| version_management.feature | Multiple version increments | @parity | ported | |
| version_management.feature | Major reset resets minor and patch | @parity | ported | |
| version_management.feature | Minor reset resets patch | @parity | ported | |
| version_management.feature | Version with custom template | @parity | ported | |
| version_management.feature | Set prefix | @parity | ported | |
| version_management.feature | Clear prefix | @parity | ported | |
| version_management.feature | Set prerelease | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Set prerelease with identifier | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Clear prerelease | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Set metadata | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Clear metadata | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Version with prerelease | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Version with metadata | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Version with prerelease and metadata | @changed @assumed | changed | stable: true\|false is source: file\|template |
| version_management.feature | Incrementing clears prerelease | @parity | ported | |
| version_management.feature | Decrement major version | @parity | ported | |
| version_management.feature | Decrement minor version | @parity | ported | |
| version_management.feature | Decrement patch version | @parity | ported | |
| version_management.feature | Decrement using short alias | @parity | ported | |
| version_management.feature | Cannot decrement below zero | @parity | ported | |
| version_management.feature | Enable prefix with default value | @parity | ported | |
| version_management.feature | Prefix status when enabled | @parity | ported | |
| version_management.feature | Prefix status when disabled | @parity | ported | |

## Scenarios the rewrite adds

| Feature | Scenario | Tags |
|---|---|---|
| bugfixes.feature | Running bump twice over the same commits bumps once | @bugfix |
| bugfixes.feature | release --force moves an existing tag to HEAD | @bugfix |
| bugfixes.feature | A tag that is not a version is not the last release | @bugfix |
| bugfixes.feature | output version and output emit render a template alike | @bugfix |
| bugfixes.feature | Editing the configuration keeps its comments | @bugfix |
| changed_behaviour.feature | bump leaves the last commit alone | @changed |
| changed_behaviour.feature | set leaves the last commit alone | @changed |
| changed_behaviour.feature | Output is json when stdout is not a terminal | @changed @assumed |
| changed_behaviour.feature | --format text asks for the plain answer | @changed @assumed |
| changed_behaviour.feature | --format json asks for json | @changed @assumed |
| changed_behaviour.feature | An unknown command is refused with 48 | @changed |
| changed_behaviour.feature | An unknown --format value is refused with 48 | @changed |
| changed_behaviour.feature | A decrement below zero fails in the 32-47 block | @changed @assumed |
| changed_behaviour.feature | There is no init hook | @changed |
| changed_behaviour.feature | --detailed-exitcode makes a success 16 | @changed @assumed |
| new_behaviour.feature | HEAD on a version tag stamps as that tag | @new @assumed @undecided |
| new_behaviour.feature | Commits past the tag stamp as the next patch, dev, with the count and the commit | @new @assumed @undecided |
| new_behaviour.feature | A dirty tree adds a timestamp | @new @assumed @undecided |
| new_behaviour.feature | A tag that is not a version is not the tag the stamp counts from | @new @assumed @undecided |
| new_behaviour.feature | bump on a tagged HEAD has nothing to bump | @new |
| new_behaviour.feature | An annotated version tag at HEAD counts as the tag | @new |
| smoke.feature | The binary reports its version | @smoke |
