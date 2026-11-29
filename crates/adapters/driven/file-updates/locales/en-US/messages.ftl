# Messages for versionator-file-updates' errors. Each id is a code without the
# crate's name, which the build prefixes; a `-fix` id says what to do about it.

file-not-found = file not found: { $file }
file-not-found-fix = create { $file }, or take its update out of the configuration
path-not-found = path not found in file: { $path } ({ $file })
path-not-found-fix = add the field { $path } to { $file }, or correct the path in the configuration
bad-path = { $path } is not a path into a document: { $cause }
unknown-format = { $file } is not a format versionator edits: json, yaml and toml are
unknown-format-fix = name the format of { $file } in its update: format: json, yaml or toml
bad-cargo-version = { $value } is not a valid Cargo version for { $file }: Cargo takes major.minor.patch with an optional pre-release and build metadata
bad-cargo-version-fix = set a version of three parts: { $value } cannot be written to { $file }
unreadable = { $file } cannot be read as { $format }: { $cause }
