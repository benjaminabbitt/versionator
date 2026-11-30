# Messages for versionator-app's errors and warnings. Each id is a code
# without the crate's name, which the build prefixes (coded_diagnostic::build);
# the variables are its args. A `-fix` id says what to do about its warning.

no-version-file = no VERSION file in { $dir } or above it
no-version-file-fix = create { $dir }/VERSION with the version, for example 0.1.0
bad-version-file = { $path } does not hold a version: { $cause }
invalid-set = { $argument } is not KEY=VALUE
emit-needs-a-format = emit needs a format or a template: a format name, --template or --template-file
deprecated-variable = the template variable { $old } is deprecated in favour of { $new }
deprecated-variable-fix = write { $new } instead of { $old }
invalid-version = { $text } is not a version: { $cause }
not-a-repository = { $dir } is not in a git repository
not-a-repository-fix = run git init in { $dir }, or work inside its repository
dirty = working directory is not clean: { $files }
dirty-fix = commit or stash { $files }; files the release writes (VERSION, the updates, the configuration) do not count
behind-tag = the version { $version } is not past the latest tag { $tag }, so there is nothing to release
behind-tag-fix = raise the version { $version } above { $tag } with versionator bump or versionator set
tag-exists = tag { $name } already exists on another commit
tag-exists-fix = release --force moves { $name } to HEAD, or raise the version
branch-exists = branch { $name } already exists on another commit
branch-exists-fix = release --force moves { $name } to HEAD, or release with --no-branch
invalid-name = invalid { $kind } name: { $name }
already-there = { $path } already exists
already-there-fix = init --force replaces { $path }
invalid-argument = { $value } is not a { $name }: use one of { $allowed }
custom-not-found = custom variable { $key } not found
custom-not-found-fix = set it with versionator config custom set { $key } <value>
