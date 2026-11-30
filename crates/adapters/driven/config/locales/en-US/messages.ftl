# Messages for versionator-config's errors and warnings. Each id is a code
# without the crate's name, which the build prefixes; a `-fix` id says what to
# do about it.

invalid-value = { $key } in { $path } is { $value }, which is not one of: { $allowed }
invalid-number = { $key } in { $path } is { $value }, which is not a whole number
unreadable = { $path } cannot be read as a configuration: { $cause }
unreadable-fix = fix { $path } ({ $cause }), or remove it to use the defaults
settings-refused = the configuration in { $path } is not usable: { $cause }
migrated = { $path } is in the old format (schema version { $from }), read as schema version { $to }
migrated-fix = in { $path }, replace the old schema version { $from } with schema_version: { $to } and use the new key names: git.hash.short_length for metadata.git.hashLength, dirty.counts for dirty.ignoreUntracked
stable-dropped = { $key } is dropped: the VERSION file holds the declared pre-release and metadata and the stamp adds its identifiers, so there is no switch between written and generated
stable-dropped-fix = delete { $key }; to change a release's pre-release or metadata, edit the VERSION file
mode-dropped = branchVersioning.mode is dropped: a branch rule adds its identifiers to the declared pre-release
mode-dropped-fix = delete branchVersioning.mode
template-unrepresentable = { $key } ({ $template }) names { $variables }, which a stamp rule cannot hold; the rule keeps the rest and has no condition
template-unrepresentable-fix = write { $key } ({ $template }) as a rule under stamp.prerelease or stamp.metadata, with the placeholders hash, short_hash, medium_hash, datetime, commits_since, branch and latest_tag ({ $variables } has none)
key-dropped = { $key } has no place in the current format and is ignored
key-dropped-fix = delete { $key } from the file
too-new = { $path } is written for schema version { $found }, and this build reads up to { $current }
io-failed = { $path } cannot be read or written: { $cause }
