# Messages for versionator-emit's errors. Each id is an error's code without
# the crate's name, which the build prefixes (coded_diagnostic::build); the
# variables are its args.

unclosed-tag = line { $line }: a tag is opened and never closed
empty-tag = line { $line }: a tag has no name
unclosed-section = line { $line }: the section { $name } is never closed
unexpected-close = line { $line }: { $name } is closed but was not opened
mismatched-close = line { $line }: the section { $expected } is closed as { $found }
invalid-delimiters = line { $line }: a delimiter change needs two delimiters without spaces or equals signs
partials-unsupported = line { $line }: the partial { $name } cannot be included; templates have no partials
unknown-variable = line { $line }: { $name } is not a template variable
not-text = line { $line }: { $name } is a list or a group, not a value, and has no text
unsupported-format = unsupported format { $format }; the formats are { $supported }
unknown-provider = unknown CI provider { $provider }; the providers are { $supported }
