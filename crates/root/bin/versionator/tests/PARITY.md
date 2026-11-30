# Parity checklist

> History. The Go build this checklist was written against is gone (the cutover
> commit deleted its tree; it remains in git history at that commit's parent), so
> the Go reference run (`rust-parity-go`) and every mention of the Go binary below
> describe how the rewrite was proved, not something that runs. The checklist
> itself is the Rust binary's acceptance suite.

The Go build's acceptance suite is the Rust rewrite's behavioural checklist.
Its 15 feature files (`tests/acceptance/features`, 199 scenarios once the
emit outline's 16 examples are counted) are copied to `../features/`, tagged,
and run by this crate's harness (`acceptance.rs`) against any versionator
binary. Without this, the rewrite would be checked against its own idea of
the old behaviour.

## Running it

| What | How |
|---|---|
| The workspace gate | `just rust-test` runs the whole checklist (`@smoke`, `@parity`, `@changed`, `@new` and `@bugfix`) against `versionator-rs` with `--format text`, and every scenario must pass. |
| The harness against the Go build | `just rust-parity-go` builds `bin/versionator` with the root justfile, requires every `@parity` scenario to pass and every `@bugfix` scenario to fail in an assertion. |
| The count | `just rust-parity-rs` runs every scenario against `versionator-rs` in report mode, counts them (`target/parity/rs.tsv`) and never fails; the gate above is the same set, fatal. |

The harness reads its settings from the environment (`tests/acceptance/settings.rs`):
`VERSIONATOR_TEST_BINARY` (the binary; default: the cargo-built `versionator-rs`),
`VERSIONATOR_TEST_TAGS` (a tag expression; default `@smoke or @parity or @changed or @new or @bugfix`),
`VERSIONATOR_TEST_EXPECT` (`pass`, `fail` or `report`),
`VERSIONATOR_TEST_FORMAT` (`text` or `json`: put `--format <it>` before every
`versionator` call, so scenarios written once also run against a binary that
answers json off a terminal; `text` when the tags are the default, none otherwise, as the Go build has no such flag) and `VERSIONATOR_TEST_REPORT` (a file for each
scenario's end).

## Tags

| Tag | Meaning | Scenarios |
|---|---|---|
| `@parity` | Same behaviour as the Go build; passes against it. | 131 |
| `@changed` | The new CLI form; the Rust expectation is written, the Go build does not meet it. | 73 (54 rewritten from Go, 19 written new) |
| `@bugfix` | A known Go bug (five, and a read that creates the VERSION file); expected to fail against the Go build. | 11 |
| `@new` | Behaviour the Go build does not have. | 64 |
| `@readpath` | Runs only `output version`, `output ci`, `output emit` and `config vars`, with the other tags; part of the workspace gate. | 99 |
| `@writepath` | Runs only the read path's commands and `set`, `bump`, `release`, `release push` and `init`; part of the workspace gate. | 212 |
| `@smoke` | The harness's own check that it is wired to a binary. | 1 |
| `@assumed` | A name or value is still a guess (see the command mapping), or an overnight decision below covers it. | 64 |
| `@slow` | Slow in the Go suite; kept. | 1 |

Go scenarios: 128 ported, 53 changed, 18 dropped (199). No scenario is
`@undecided`: the five open decisions are settled and recorded below.

Seven Go scenarios never ran in the Go suite: a step's quoted text held
escaped quotes (`the output should contain "\"name\": ..."`) or a step was
never defined (`an uncommitted file`), and godog's non-strict mode reports such
a scenario as undefined and passes. The harness's step patterns take text to the
last quote and it defines the missing step, so those seven run: six pass against
the Go build as `@parity`, and the seventh (the schema's global flags) is
`@changed`.

Fixtures that write a prefixed VERSION (`a VERSION file with prefix "v"`) stay
as they are where the scenario does not depend on the prefix: a prefixed VERSION
is still read, with a warning. Where the assertion is about the prefix (the
CI variables, `config prefix`, `output version`), the scenario is `@changed`
and uses a bare VERSION with the prefix in config.

## Decisions

| Task | Decision | Where it shows |
|---|---|---|
| unlovely-referee | VERSION is bare SemVer. The prefix comes only from config or the template. A prefixed VERSION is read with a warning and a fix that rewrites it bare; `v1.2.3` with prefix `v` renders `v1.2.3`, never `vv1.2.3`. | `version_prefix.feature`; `config prefix` and `output version` scenarios are `@changed`; the CI scenarios use a bare VERSION and `prefix: v` in config. |
| subsonic-gentleman | One model: VERSION holds the declared pre-release (`1.3.0-rc.1`), stamp rules append identifiers after it. The stable/generated split, `--force` gating and the per-call `--prerelease`/`--metadata` options are dropped; `config prerelease\|metadata` shrinks to what remains; old keys migrate on read. | 18 Go scenarios dropped, 21 `@changed` without configuration; `declared_prerelease.feature`; `changed_behaviour.feature` (the removed options are refused, old keys are read). |
| cryptic-camisole | While major is 0 a breaking change bumps the minor (0.4.2 -> 0.5.0) and a feature the patch; `bump.pre_1_0: unstable\|strict`, default `unstable` (key name assumed); `+semver:major` forces 1.0.0. | `bump_pre_1_0.feature`: `@changed` where the Go build differs, `@parity` where it agrees (1.4.2, `+semver:major`, a fix). |
| crying-tarnish | A dirty tree on a tag counts as dev.0: `v1.2.4-dev.0+g<hash>.<datetime>Z`. Only on-tag and clean is bare `v1.2.3`. | `new_behaviour.feature`. |
| pushy-pasture | Superseded by the stamp scheme: there is no default `+dirty` rule; the datetime in the metadata marks a dirty build, the JSON always carries `dirty`, and a user rule can still add the word. | `new_behaviour.feature` (the spelling of rules in the config is assumed). |
| CI flag | `output ci --format=<provider>` is `--provider <name>`, detected from the CI environment when omitted. | `ci_command.feature`: all 12 `@changed`, plus the detection scenario. |

## Command mapping

`settled` is in a recorded decision or the plan; `assumed` is this checklist's
guess, and `@assumed` marks the scenarios that use it. Every row is
implemented and every scenario of the checklist passes against `versionator-rs`.

| Go | Rust | |
|---|---|---|
| `--format` only on `output ci` (`shell`, `github`, ...) | global `--format json\|text`, json when stdout is not a terminal | settled |
| `output ci --format=<provider>` | `output ci --provider <name>`; detected from the CI environment when omitted | settled |
| exit code 1 for any error | 0; 16-31 successes with `--detailed-exitcode`; 32-47 failures; 48-63 refusals (usage errors are 48) | settled |
| `dirty.ignoreUntracked: true` | `dirty.counts: tracked` (`all` is the default) | settled |
| `release.createBranch: true\|false` | `release.branch: create\|none` | settled |
| config files carry no version | `schema_version: 1` | settled |
| a prefix in the VERSION file (`v1.2.3`), `config prefix` writes it there, `--prefix` | the prefix is config's: `config prefix set v` writes `prefix: v`; a prefixed VERSION is read with a warning and a fix; no `--prefix` on `output version` | settled (the flag's removal assumed) |
| `prerelease.stable` / `metadata.stable`, `template`, `git.hashLength` | gone; migrated on read | settled |
| `config prerelease\|metadata set\|clear` refused unless stable; `--force` | never refused; `--force` is gone (refused as a usage error, 48) | settled |
| `config prerelease\|metadata stable [true\|false]`, `template` | gone | settled |
| `config prerelease\|metadata status` prints `Stable:` and `Template:` | `status` stays and prints the declared value | assumed |
| `output version\|emit --prerelease[=t]`, `--metadata[=t]` | gone | settled |
| bump: a breaking change is always major | while major is 0, minor; a feature is patch; `bump.pre_1_0: unstable\|strict` | settled (the key's name assumed, as the task says) |
| `bump` amends the last commit; `bump --no-amend` | `bump` never amends; `--no-amend` is gone | settled (the flag's removal assumed) |
| `set` | never amends | settled |
| `bump` counts from the last tag of any name; adds to the VERSION file | counts from the last version tag; computes from it, so a second run changes nothing | settled (`@bugfix`) |
| `release --force` fails when the tag exists | moves the tag to HEAD | settled (`@bugfix`) |
| `output version -t` leaves pre-release and metadata out | renders what `output emit -t` renders | settled (`@bugfix`) |
| config edits rewrite the file, dropping comments | edits keep comments | settled (`@bugfix`) |
| `init hook [--uninstall]` | no init hook; the word is refused (48) | settled |
| `--ignore-untracked` | unchanged | assumed |
| `--log-format` | gone with the logger; `support schema` lists `format` and `detailed-exitcode` as global flags | assumed |
| no stamp | `output version` prints the stamp (`--format json` adds its parts: core, prerelease, on_tag, dirty, hash, latest_tag, commits_since; key names assumed), in the setuptools_scm shape in SemVer: ordering in the pre-release, identity in the build metadata. `v1.2.3` on a clean tag; otherwise `v<target>-dev.<count>+g<hash>`, with `.<datetime>` (`20261127T143000Z`: UTC, ISO 8601 basic, with its Z, since a `:` cannot be in an identifier) added to the metadata when dirty (`v1.2.4-dev.5+gabc1234`, `v1.2.4-dev.5+gabc1234.20261127T143000Z`); a dirty tree on the tag is `dev.0`; the target is VERSION when it is ahead of the latest release tag, else the tag's next patch (a warning only when VERSION is behind the tag); with no release tag the count is from the root commit (`v0.1.0-dev.42+gabc1234`); a declared pre-release keeps its identifiers and `dev.<count>` follows them (`v1.3.0-rc.1.dev.5+gabc1234`); the hash is never in the pre-release | settled |
| template variables are PascalCase (`{{MajorMinorPatch}}`); an unknown one renders empty | snake_case, dotted for groups (`{{major_minor_patch}}`, `{{commit.author}}`, `{{build.date_utc}}`); the old names render with a deprecation warning; an unknown name is an error; values are rendered raw (no HTML escaping); every datetime is RFC 3339, so `date_time_dirty` and the compact datetimes are gone | settled (the new names assumed: one per old name, groups `commit.*` and `build.*`) |
| `{{x}}` is HTML-escaped; `metadata.git.hashLength` and `VERSIONATOR_HASH_LENGTH` set the hash length | `git.hash.short_length` (default 7) and a medium length; the old key migrates onto it and the variable is dropped | settled (the key spelling assumed; the config is wired later) |
| a `BREAKING CHANGE:` footer counts only under a conventional header; `+semver:major` matches by prefix | the footer counts on any message; a marker is a whole word | settled (`@bugfix`) |
| the lexer refuses `1.0.0-vendor`, pseudo-versions and `1.0.0+5-x` | accepted (valid SemVer); `1.0.*` still refused | settled (`@bugfix`) |
| a prefixed VERSION keeps its prefix | with no configured prefix it renders bare, with a warning and the fix that rewrites VERSION bare | settled |
| the metadata rules | the default template's rules are `g<short hash>` (off the tag, or dirty on it) and the datetime (dirty); there is no `+dirty` rule; removing them (`stamp.metadata: []` assumed) leaves `dev.<count>` alone; JSON always carries `dirty` | rules settled; their spelling assumed |
| `output version\|emit`, `config custom\|vars\|prefix`, `init`, `support schema\|completion`, `release`, `bump` and its levels | unchanged | assumed |
| `config prefix set\|enable\|disable\|status`, `v` or `V` only | `enable` writes `prefix: v`, `disable` writes `prefix: ""`; `status` prints `ENABLED (v)` or `DISABLED` | settled |
| `config prerelease\|metadata`: `set`, `clear`, `status` | the same three, writing the VERSION file and the configured updates; `stable`, `template`, `enable` and `disable` are gone with the stable/generated switch | settled |
| the stamp's rules have no command | `config stamp list\|add\|remove\|reset`: a target (`prerelease` or `metadata`), conditions (`--when`, repeatable), a value | assumed |
| `dirty`, `release.branch`, the release templates and `updates` have no command | `config dirty set\|status`, `config release branch\|set\|status`, `config updates list\|add\|remove` | assumed |
| `support completion` is cobra's (`__start_versionator`) | clap's: the bash function is `_versionator` (`@changed`) | assumed |
| `support schema` lists `increment` as a subcommand | it is the positional's value, so `"name": "increment"` is still there; `--config` prints the JSON Schema of the schema-1 configuration; always JSON | assumed |
| the Go docs generator (node) | `docs-generate` (Rust, from the schema on stdin) writes `docs/docs/commands/rust/` and `docs/docs/templates/rust/`, each page marked generated; the Go pages stay (`just docs-generate`, `just docs-generate-go`) | settled |

Output wording (`not clean`, `already exists`, `unsupported`, `Would bump`) is
carried over as written: Rust messages come from Fluent catalogs and the
scenarios say what they must still contain. The prefixed-VERSION warning's
wording is not fixed: its scenario asks only that the error output names the
VERSION and a fix.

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
| ci_command.feature | Shell format output | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | GitLab CI format output | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | Azure DevOps format output | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | Jenkins format output | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | GitHub Actions format output | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | CircleCI format output | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | Variable prefix | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | Output to file | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | CI includes git info | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | CI includes build number | @changed | changed | output ci --format=<provider> is --provider <name> |
| ci_command.feature | CI with prerelease version | @changed | changed | output ci --format=<provider> is --provider <name>; the VERSION file is bare, the prefix is config's |
| ci_command.feature | CI with metadata version | @changed | changed | output ci --format=<provider> is --provider <name>; the VERSION file is bare, the prefix is config's |
| cli_schema.feature | Generate JSON schema | @parity @assumed | ported | |
| cli_schema.feature | Schema includes version command | @parity @assumed | ported | |
| cli_schema.feature | Schema includes global flags | @changed @assumed | changed | the global flags are --format and --detailed-exitcode; --log-format is gone with the logger |
| cli_schema.feature | Schema includes subcommands | @parity @assumed | ported | |
| cli_schema.feature | Schema includes template variables | @changed @assumed | changed | the variables are snake_case (the old names are aliases) |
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
| custom_config.feature | Show template variables | @changed @assumed | changed | the variables are snake_case (the old names are aliases) |
| custom_config.feature | Vars shows VCS info | @changed @assumed | changed | the variables are snake_case (the old names are aliases) |
| custom_config.feature | Vars shows build timestamps | @changed @assumed | changed | the variables are snake_case (the old names are aliases) |
| dirty_tracking.feature | By default an untracked file makes the tree dirty | @parity | ported | |
| dirty_tracking.feature | dirty.ignoreUntracked leaves untracked files out | @changed | changed | dirty.ignoreUntracked: true is dirty.counts: tracked; date_time_dirty is gone: there is one datetime form |
| dirty_tracking.feature | --ignore-untracked leaves untracked files out without config | @changed @assumed | changed | --ignore-untracked kept as the Go flag name (assumed); date_time_dirty is gone: there is one datetime form |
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
| integration.feature | Build metadata workflow | @parity | ported | the --metadata flag is gone; the template alone renders |
| integration.feature | Configuration file usage | | dropped | metadata.template and the --prefix/--metadata flags go with the stable/generated split; the +dirty rule is the one configured metadata |
| integration.feature | Custom variables in template | @parity | ported | |
| integration.feature | Override custom variables via CLI | @parity | ported | |
| integration.feature | Multi-commit release cycle | @parity @slow | ported | |
| prerelease_metadata.feature | Set prerelease when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| prerelease_metadata.feature | Clear prerelease when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| prerelease_metadata.feature | Prerelease status shows stable mode | @changed @assumed | changed | status stays and reports the declared pre-release (assumed); there is no stable mode |
| prerelease_metadata.feature | Prerelease status shows dynamic mode | | dropped | the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| prerelease_metadata.feature | Set prerelease template | | dropped | config prerelease template sets the generated template; the template is gone and set covers the declared value |
| prerelease_metadata.feature | Set metadata when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| prerelease_metadata.feature | Clear metadata when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| prerelease_metadata.feature | Metadata status shows stable mode | @changed @assumed | changed | status stays and reports the declared metadata (assumed); there is no stable mode |
| prerelease_metadata.feature | Metadata status shows dynamic mode | | dropped | the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| prerelease_metadata.feature | Set metadata template when stable is true | | dropped | config metadata template sets the generated template; the template is gone and set covers the declared value |
| prerelease_metadata.feature | Full SemVer with prerelease and metadata | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| prerelease_metadata.feature | Prerelease with dots separator | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| prerelease_metadata.feature | Metadata with dots separator | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| shell_completion.feature | Generate bash completion | @parity | ported | |
| shell_completion.feature | Generate zsh completion | @parity | ported | |
| shell_completion.feature | Generate fish completion | @parity | ported | |
| shell_completion.feature | Generate powershell completion | @parity | ported | |
| shell_completion.feature | Invalid shell returns error | @parity | ported | |
| shell_completion.feature | No shell argument returns error | @parity | ported | |
| stability.feature | Default stability is false for both prerelease and metadata | | dropped | the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| stability.feature | Default templates are applied when stable is false | | dropped | the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| stability.feature | Set prerelease stability to true | | dropped | there is no stability to set: the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| stability.feature | Set metadata stability to true | | dropped | there is no stability to set: the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| stability.feature | Set prerelease succeeds when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| stability.feature | Set prerelease fails when stable is false | | dropped | set is never refused: no stable/generated split, no --force gating |
| stability.feature | Set prerelease with force sets template when stable is false | | dropped | --force gating and the generated template are gone |
| stability.feature | Set metadata succeeds when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| stability.feature | Set metadata fails when stable is false | | dropped | set is never refused: no stable/generated split, no --force gating |
| stability.feature | Set metadata with force sets template when stable is false | | dropped | --force gating and the generated template are gone |
| stability.feature | Clear prerelease succeeds when stable is true | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| stability.feature | Clear prerelease fails when stable is false | | dropped | clear is never refused: no stable/generated split |
| stability.feature | Emit uses templates when stable is false | | dropped | the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| stability.feature | Emit uses VERSION file when stable is true | @changed | changed | emit uses the VERSION file's pre-release; no configuration |
| stability.feature | Mixed stability - prerelease stable, metadata dynamic | | dropped | the stable/generated split is gone: the VERSION file holds the declared pre-release and stamp rules append identifiers after it |
| version_discovery.feature | Find VERSION file in current directory | @parity | ported | |
| version_discovery.feature | Find VERSION file in parent directory | @parity | ported | |
| version_discovery.feature | Find VERSION file in grandparent directory | @parity | ported | |
| version_discovery.feature | Nested project has its own VERSION file | @parity | ported | |
| version_discovery.feature | Parent VERSION unchanged when subproject has its own | @parity | ported | |
| version_discovery.feature | Increment version in nested project | @parity | ported | |
| version_discovery.feature | Parent version unaffected by nested increment | @parity | ported | |
| version_discovery.feature | Create VERSION in current directory when not found | @bugfix | rewritten as: Reading the version never creates a VERSION file | exit 48, no file |
| version_discovery.feature | Multiple levels of nested projects | @parity | ported | |
| version_discovery.feature | Walk up finds closest VERSION in middle level | @parity | ported | |
| version_emission.feature | Emit Python format | @parity | ported | |
| version_emission.feature | Emit JSON format | @parity | ported | |
| version_emission.feature | Emit Go format | @parity | ported | |
| version_emission.feature | Emit to file | @parity | ported | |
| version_emission.feature | Emit with prerelease template | | dropped | --prerelease[=template] is gone: the VERSION file holds the pre-release |
| version_emission.feature | Emit with metadata template | | dropped | --metadata[=template] is gone: the VERSION file holds the metadata |
| version_emission.feature | Emit custom template | @parity | ported | |
| version_emission.feature | Emit dump template | @changed @assumed | changed | the templates use the current variable names; the old ones still render, with a warning |
| version_emission.feature | Emit dump to file | @changed @assumed | changed | the templates use the current variable names; the old ones still render, with a warning |
| version_emission.feature | Emit with template file | @parity | ported | |
| version_emission.feature | Emit all supported formats (16 examples) | @parity | ported | |
| version_management.feature | Display current version | @parity | ported | |
| version_management.feature | Display version with prefix | @changed | changed | the prefix comes from config, not from the VERSION file or a --prefix flag |
| version_management.feature | Increment major version | @parity | ported | |
| version_management.feature | Increment minor version | @parity | ported | |
| version_management.feature | Increment patch version | @parity | ported | |
| version_management.feature | Multiple version increments | @parity | ported | |
| version_management.feature | Major reset resets minor and patch | @parity | ported | |
| version_management.feature | Minor reset resets patch | @parity | ported | |
| version_management.feature | Version with custom template | @parity | ported | |
| version_management.feature | Set prefix | @changed | changed | the prefix is config's, never the VERSION file's |
| version_management.feature | Clear prefix | @changed | changed | the prefix is config's, never the VERSION file's |
| version_management.feature | Set prerelease | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Set prerelease with identifier | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Clear prerelease | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Set metadata | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Clear metadata | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Version with prerelease | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Version with metadata | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Version with prerelease and metadata | @changed | changed | the VERSION file holds the declared pre-release and metadata; set and clear need no configuration |
| version_management.feature | Incrementing clears prerelease | @parity | ported | |
| version_management.feature | Decrement major version | @parity | ported | |
| version_management.feature | Decrement minor version | @parity | ported | |
| version_management.feature | Decrement patch version | @parity | ported | |
| version_management.feature | Decrement using short alias | @parity | ported | |
| version_management.feature | Cannot decrement below zero | @parity | ported | |
| version_management.feature | Enable prefix with default value | @changed | changed | the prefix is config's, never the VERSION file's |
| version_management.feature | Prefix status when enabled | @parity | ported | |
| version_management.feature | Prefix status when disabled | @parity | ported | |

## Scenarios the rewrite adds

| Feature | Scenario | Tags |
|---|---|---|
| ci_command.feature | The provider is detected from the CI environment when omitted | @new |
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
| changed_behaviour.feature | --force is gone: set is never gated | @changed |
| changed_behaviour.feature | The per-call --prerelease option is gone | @changed |
| changed_behaviour.feature | The per-call --metadata option is gone | @changed |
| changed_behaviour.feature | A configuration with the old stable and template keys is read | @new |
| changed_behaviour.feature | A template variable that does not exist is an error | @changed @assumed |
| changed_behaviour.feature | An old variable name renders and is reported as deprecated | @changed @assumed |
| new_behaviour.feature | HEAD on a version tag, clean, stamps as that tag | @new |
| new_behaviour.feature | Commits past the tag stamp as the next patch, dev, with the count and the commit | @new |
| new_behaviour.feature | A dirty tree adds the datetime to the metadata | @new |
| new_behaviour.feature | A dirty tree on the tag is treated like ahead | @new |
| new_behaviour.feature | A user may remove the metadata rules | @new @assumed |
| new_behaviour.feature | The JSON carries dirty when the tree is clean | @new |
| new_behaviour.feature | The JSON carries dirty when the tree is dirty | @new |
| new_behaviour.feature | The JSON carries the stamp and its parts | @new @assumed |
| new_behaviour.feature | A tag that is not a version is not the tag the stamp counts from | @new |
| new_behaviour.feature | An annotated version tag at HEAD counts as the tag | @new |
| new_behaviour.feature | A template can tell a release from a build | @new @assumed |
| new_behaviour.feature | bump on a tagged HEAD has nothing to bump | @new |
| new_behaviour.feature | A shallow clone off a tag is declined with the fix | @new |
| new_behaviour.feature | A shallow clone on its tag still stamps as the tag | @new |
| new_behaviour.feature | A detached HEAD takes its branch from the CI variables | @new |
| new_behaviour.feature | A detached HEAD with no CI branch matches no branch rule | @new |
| declared_prerelease.feature | On the tag the stamp is the declared version | @new |
| declared_prerelease.feature | Commits past the tag put dev.<count> after the pre-release and the commit in the metadata | @new |
| declared_prerelease.feature | A dirty tree adds the datetime to the metadata | @new |
| version_prefix.feature | A prefixed VERSION with the prefix in config renders it once | @new |
| version_prefix.feature | A prefixed VERSION is read with a warning and a fix | @new @assumed |
| version_prefix.feature | A bare VERSION is read without a warning | @new |
| version_prefix.feature | The prefix in config is applied to a bare VERSION | @new |
| bump_pre_1_0.feature | A breaking change at 0.4.2 bumps the minor | @changed |
| bump_pre_1_0.feature | A feature at 0.4.2 bumps the patch | @changed |
| bump_pre_1_0.feature | A fix at 0.4.2 bumps the patch | @parity |
| bump_pre_1_0.feature | +semver:major at 0.4.2 forces 1.0.0 | @parity |
| bump_pre_1_0.feature | Strict mode at 0.4.2 reads a breaking change as major | @changed @assumed |
| bump_pre_1_0.feature | Strict mode at 0.4.2 bumps the minor for a feature | @changed @assumed |
| bump_pre_1_0.feature | A breaking change at 1.4.2 bumps the major | @parity |
| commit_forms.feature | A BREAKING CHANGE footer counts on any message | @bugfix |
| commit_forms.feature | +semver:majority is not a marker | @bugfix |
| commit_forms.feature | An explicit marker wins over a footer | @parity |
| version_forms.feature | set accepts a pre-release identifier that starts with v | @bugfix |
| version_forms.feature | set accepts a Go pseudo-version | @bugfix |
| version_forms.feature | set accepts metadata of digits and a dash | @bugfix |
| version_forms.feature | set refuses a wildcard | @parity |
| stamp_placement.feature | With no release tag the commits are counted from the root commit | @new |
| stamp_placement.feature | A dirty tree with no release tag adds the datetime to the metadata | @new |
| stamp_placement.feature | A tag that is not a version is no release tag | @new |
| stamp_placement.feature | A VERSION ahead of the latest tag is its own target | @new |
| stamp_placement.feature | A VERSION equal to the latest tag targets the tag's next patch without a warning | @new |
| stamp_placement.feature | A VERSION behind the latest tag targets the tag's next patch and warns | @new @assumed |
| stamp_placement.feature | A prefixed VERSION with no configured prefix renders bare and offers the fix | @new @assumed |
| stamp_placement.feature | The short hash length is configurable | @new @assumed |
| stamp_placement.feature | The old hashLength key migrates onto it | @new @assumed |
| smoke.feature | The binary reports its version | @smoke |

## Overnight decisions (for owner review)

Choices made without asking, on the suite's conventions, SemVer practice, or
Go's behaviour where nothing else decided. Each scenario they touch is
`@assumed`.

| Question | Options | Choice and reason |
|---|---|---|
| The prefix of a release tag where the configuration names none | bare; `v`; the VERSION file's own | `v` (Go's historical `v1.2.3`; `bugfixes.feature`'s `release --force` needs it). `prefix: ""` means none. `output version` stays bare where unconfigured. |
| What the clean-tree check lets through | nothing; VERSION only; VERSION, the configuration and the update targets | The last: the Go scenarios release with an untracked configuration and update files in the tree. Other changes, counted by `dirty.counts`, are refused (48). |
| What a release commits | VERSION only; VERSION and the update files | VERSION and every update file that changed, in one new commit `chore(release): <tag>`; never an amend, no hook skipped. |
| `set` without a VERSION file | create it; refuse | Refuse (48) with the fix; `init` creates it. Reading and writing never create VERSION by side effect. |
| `bump` with no release tag | refuse; count from VERSION | Count from VERSION, as Go: it is then not idempotent until a tag exists. With a tag the bump is computed from the tag, so the same commits give the same version. |
| `bump` where VERSION is already past what the commits ask | lower it; leave it | Leave it: a bump never lowers. |
| `bump --mode` default | `all`; `semver`; `conventional` | `all`, as Go. |
| A release whose VERSION equals the latest tag's version under another tag name | refuse; release | Refuse as not past the latest tag; the same tag at HEAD is the idempotent success. |
| Exit class of the write path's refusals | 32 or 48 | 48: not clean, behind the tag, tag or branch on another commit, a name git refuses, `--set`/version not valid, no VERSION. 32: a failed git command, a file that is not its format. |
| A tag or branch name that starts with `-` | refuse; pass after `--` | Refuse as invalid before writing anything: git itself refuses such a tag name. Names still go to git as full refs or after `--`. |
| `release push` | separate remote flag; fixed remote | `--remote` (default `origin`); one `git push --atomic`; where it fails the tag and branch this run made are deleted. `--force` also forces the push. |
| `--force` of `release` | tag only; tag and branch | Both: a tag or branch on another commit moves. |
| Which version the update templates see | the stamp; the declared version | The declared version (no stamp), with the prefix as configured (empty where none), so `package.json` carries `1.2.3`, not `1.2.4-dev.3+g...`. |
| The `Prefix` of update templates during a release | `v`; empty | Empty where none is configured; only the tag, branch and message templates see `v`. |
| `init`'s first version and the lefthook hook | 0.0.1 or 0.1.0; keep `init hook` | 0.0.1 (Go's); `init hook` is gone (usage, 48). The lefthook snippet is in `init --help`. |
| A Go template that names what a rule cannot hold | refuse the file; drop the rule; keep the rest | Keep the rest as one rule with no condition, and warn naming the variables. A migrated `prerelease.template` or `metadata.template` is unconditional and, for metadata, replaces the default metadata rules. |
| Go keys with no place in the current format | ignore; warn | Warn for each, by path (`logging.output`, an unknown key): the walk knows the Go file's keys and nothing else. `custom` and `updates` children are the user's. |
| The multi-line value of a GitHub Actions output | heredoc form; refuse | Known gap: values are written as `name=value`; a value with a newline is not delimited. No value versionator makes has one. |
| `release` and Cargo.lock | sync; leave | Leave: only the configured fields are edited. |
| `latest_tag` in JSON | bare version; tag name | Both: `latest_tag` is the tag as git names it, `latest_version` the version it names. |

## Overnight decisions, phase 5

| Question | Options | Choice and reason |
|---|---|---|
| What a config write does to a Go-era file | refuse; write beside it; carry it to schema 1 | Carry it to schema 1 in the same edit, as edits to its own text (the keys that became others are replaced, a key nothing models stays, comments stay), and say so. No backup file: the file is in git, and a backup would make the tree dirty. |
| Where the configuration is written | the working directory; beside VERSION | Beside the VERSION file when one is found, else the working directory. |
| A configuration an edit would make invalid | write it; refuse | Refuse (48) and write nothing: the result must load. |
| What a `config stamp add` writes | the new rule; the target's whole list | The whole list, defaults included: a given list replaces the defaults, so the new rule alone would drop them. |
| `config prerelease enable\|disable\|stable\|template` | keep; remove | Removed with the model they belonged to. |
| `config custom get` of a name that is not set | empty; refuse | Refuse (48), "not found"; `delete` of one is fine. |
| The order of `config custom list` | file order; sorted | Sorted by name (the file is read as a map). |
| The completion scripts' program name | the binary's (`versionator-rs`); `versionator` | `versionator`: the scripts are for the name the program is installed under at cutover. |
| The Go docs generator | rewrite in node; Rust | Rust, reading the schema from stdin; the node script is left as it is. |
| The gate kit | copy as is; adapt | The kit at 5182f21, with two deviations written in `gates/README.md`: the Rust recipes' file is `rust.justfile`, and `go.mod` and `go.sum` are removed from the throwaway tree before cherenkov runs (it picks Go for a directory with a go.mod). |

## Overnight decisions, phase 6 (the cutover)

| Question | Options | Choice and reason |
|---|---|---|
| The release flow | the Go GoReleaser flow; the suite's | The suite's (ctxloom's `release.yml`): ctxloom/ci's reusable `binaries.yml` and `release.yml`, pinned at fa01764, on a pushed `v*` tag: archives and debug files for linux-x86_64, windows-x86_64, macos-arm64 and macos-x86_64, `install.sh`, `install.ps1` and `SHA256SUMS`. A tag that is not VERSION's is refused before anything is built. |
| Auto-tag on merge | keep the Go `auto-release.yml`; drop | Dropped: the suite does not do it (ctxloom's release is cut by a person). The Version Guard stays, as a job of `rust-ci.yml`: a pull request whose VERSION is already tagged fails. |
| How versionator versions itself | a Go-era config; `updates:` in a schema-1 config | `.versionator.yaml` (schema 1) writes the version into the binary's crate (`updates:`); `just rust-set-version <v>` runs the repository's own binary (`versionator set`). VERSION is 2.0.0, written by it; the owner tags `v2.0.0`. |
| What names the release files | the stamp; the crate's version | `versionator --format json version` (`.version`), the crate's version: ctxloom/ci's package step runs `<bin> version --format json` and the pinned `binaries.yml` has no input for another command, so `version` is a command (`@new`, in `smoke.feature`). |
| The binary's name | `versionator-rs`; `versionator` | `versionator`; the acceptance harness's default binary is the cargo-built one. |
| The scheduled mutation job | none; the kit's | The kit's `mutation` job in `rust-ci.yml` (weekly, and on dispatch); `CHERENKOV_REV` is a placeholder the job refuses to run with. |
| reprise in CI | add; leave | Left out: rust-support's `ci.yml` does not run it, and reprise has no published release to install. It stays a pre-commit gate and `just rust-reprise`. |
| The Go-era channels | delete; replace; disable | Disabled, not deleted, each with a `TODO(owner)` at its file: the Homebrew cask (`.goreleaser.yaml`), the container images (`Containerfile`, and the job in `.github/disabled-channels/release-go-channels.yml`), the devcontainer feature (`src/versionator/`, `publish-feature.yml`, manual only and its job off). `go install github.com/benjaminabbitt/versionator` ends with `go.mod`: the module is gone, and no flag can keep it. Options for each are below. |
| The website | rewrite every page; swap the generated and the entry pages | The command reference and the variables page are the binary's (`just docs-generate`; `docs.yml` builds with the Rust binary), and the installation, quick-start, intro and configuration pages are rewritten. The concept, integration, templates and shell-completion pages are still the Go-era text: they need an owner read, page by page. |
| The development container | keep Go; Rust | Rust: the toolchain `rust-toolchain.toml` names, just, nextest, deny, lefthook and gdb. |
| `setup-versionator` | here; ctxloom/ci | It is not in this repository: it is ctxloom/ci's, and its `versionator-version` input defaults to the Go-era 0.3.0. It must install the Rust binary once a release exists. |
| `AGENTS.md` and the ctxloom-managed agent files | rewrite; leave | Left: ctxloom generates them, and they still carry the Go guidelines. Regenerate them (the profiles name the Go development fragments). |
| `reprise` and the Go sources | keep scanning the Go tree | The Go tree is gone: scans cover the crates, and the docs generator's output is excluded. |

### The channels, and what each could become

| Channel | State now | Options |
|---|---|---|
| GitHub release binaries | new: `release.yml` | None to decide: it is the suite's. |
| Homebrew cask | disabled (`.goreleaser.yaml`) | A cask in a tap over the Rust archives (a small workflow on release); or retire it. |
| Container images (ghcr.io) | disabled (`Containerfile`, `.github/disabled-channels/`) | Build `FROM scratch` from the linux archive in a job after the release; or retire them. |
| Devcontainer feature | disabled (`src/versionator/install.sh`, `publish-feature.yml`) | Make `install.sh` fetch the release archive (the suite's installer does) and turn the publish job on; or retire the feature. |
| `go install` | ends with the Go module | `cargo install --git https://github.com/benjaminabbitt/versionator versionator` replaces it; nothing to keep. |
| crates.io | not published (`publish = false` everywhere) | Out of scope: undecided. |

