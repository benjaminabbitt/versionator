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
