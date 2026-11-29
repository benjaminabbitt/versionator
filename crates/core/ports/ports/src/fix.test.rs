use coded_diagnostic::{Diagnostic, Report};

use super::*;

#[test]
fn test_the_fix_has_the_code_with_fix_and_the_same_arguments() {
    let error = Report::new("some-code").arg("dir", "/p");
    let fix = FixOf::of(&error);
    assert_eq!(fix.code(), "some-code-fix");
    assert_eq!(fix.args().len(), 1);
    assert_eq!(fix.args()[0].0, "dir");
    assert_eq!(fix.to_string(), "some-code-fix dir=/p");
}

#[test]
fn test_boxed_is_the_same_diagnostic() {
    let error = Report::new("c");
    assert_eq!(FixOf::boxed(&error).code(), "c-fix");
}
