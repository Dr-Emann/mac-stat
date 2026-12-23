//! A path cannot be used where an attribute allowed in bulk reads is required.

// @spec CAT-MARK-004, CAT-MARK-006
use mac_stat::{AllowedInBulk, common};

fn bulk<A: AllowedInBulk>() {}

fn main() {
    bulk::<common::full_path>();
}
