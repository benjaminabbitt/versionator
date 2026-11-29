# Messages for versionator-version's errors. Each id is an error's code
# without the crate's name, which the build prefixes
# (coded_diagnostic::build); the variables are its args.

empty = the version is empty
unexpected-character = unexpected { $found } at position { $position } of the version
unexpected-end = the version ends where { $expected } is needed
leading-zero = { $part } has a leading zero; a number in a version has none
empty-identifier = an empty identifier in the { $section } of the version
invalid-character = { $character } is not allowed in a { $section } identifier; use letters, digits and dashes
number-too-large = { $number } is too large for a version number
too-many-components = a version has at most four numbers
not-semver = a SemVer version has no { $reason }
cannot-decrement = the { $level } version is already 0 and cannot be decremented
invalid-prefix = { $prefix } is not a version prefix; the prefix is v or V
unknown-level = { $level } is not a version level; use major, minor or patch
