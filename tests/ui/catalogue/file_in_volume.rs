//! A file attribute cannot be used where one allowed for volumes is required.

// @spec CAT-MARK-005, CAT-MARK-006
use mac_stat::{AllowedForVolumes, file};

fn volume<A: AllowedForVolumes>() {}

fn main() {
    volume::<file::data_length>();
}
