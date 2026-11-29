# Messages for versionator-stamp's errors. Each id is an error's code without
# the crate's name, which the build prefixes (coded_diagnostic::build); the
# variables are its args.

invalid-date-time = the { $field } { $value } is not a valid UTC date and time
invalid-condition = { $condition } is not a rule condition; use on-tag, off-tag, dirty, clean, branch:GLOB or not-branch:GLOB
unknown-placeholder = rule { $rule } uses { $name }, which is not a value a stamp rule can name
unterminated-placeholder = rule { $rule } opens a { "{" } that is never closed
invalid-identifier = { $value } is not a SemVer identifier: { $cause }
invalid-hash-length = the hash lengths { $short } and { $medium } are not valid; each is from 1 to 64 and the short one is not longer than the medium one
prefixed-version = the VERSION file has the prefix { $found }; it holds bare SemVer, { $bare }
prefixed-version-fix = remove the { $found } so the VERSION file reads { $bare }, and set the prefix in the configuration
not-ahead-of-tag = the version { $version } is not ahead of the latest tag { $tag }, so the build targets the tag's next patch
not-ahead-of-tag-fix = raise the version in the VERSION file above { $tag }; { $version } is not ahead of it
