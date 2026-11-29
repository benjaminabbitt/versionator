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
