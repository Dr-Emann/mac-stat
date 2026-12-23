//! Misuse of the library that must not compile, and the errors it gives.
//!
//! The expected errors are those of Rust 1.100, and other versions may word them differently.
//! To move to another version, change it here, run `TRYBUILD=overwrite cargo test --test ui`, and
//! check in the diff that each error still gives the reason its test describes.
//! On any other version, leave this test out with `--skip misuse_does_not_compile`.

use trybuild::TestCases;

#[test]
fn misuse_does_not_compile() {
    let cases = TestCases::new();
    // Some errors appear only in a full build, which `trybuild` does only if a case must pass.
    cases.pass("tests/ui/valid_declaration.rs");
    for component in ["catalogue", "metadata", "reading", "writing"] {
        cases.compile_fail(format!("tests/ui/{component}/*.rs"));
    }
}
