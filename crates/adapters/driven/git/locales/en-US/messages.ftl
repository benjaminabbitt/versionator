# Messages for versionator-git's errors. Each id is a code without the crate's
# name, which the build prefixes; a `-fix` id says what to do about its error.

shallow-clone = this is a shallow clone, so the commits since the latest tag cannot be counted
shallow-clone-fix = fetch the whole history and the tags: git fetch --tags --unshallow (in GitHub Actions, actions/checkout with fetch-depth: 0)
no-commits = the repository in { $dir } has no commit yet
no-commits-fix = make a first commit in { $dir }
git-failed = git { $command } failed in { $dir }: { $stderr }
git-output = git { $command } printed what versionator cannot read: { $output }
run-failed = could not run git: { $cause }
