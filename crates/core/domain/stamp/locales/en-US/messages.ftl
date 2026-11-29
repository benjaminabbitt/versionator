# Messages for versionator-stamp's errors. Each id is an error's code without
# the crate's name, which the build prefixes (coded_diagnostic::build); the
# variables are its args.

invalid-date-time = the { $field } { $value } is not a valid UTC date and time
invalid-condition = { $condition } is not a rule condition; use on-tag, off-tag, dirty, clean, branch:GLOB or not-branch:GLOB
unknown-placeholder = rule { $rule } uses { $name }, which is not a value a stamp rule can name
unterminated-placeholder = rule { $rule } opens a { "{" } that is never closed
invalid-identifier = { $value } is not a SemVer identifier: { $cause }
