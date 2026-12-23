//! An attribute that cannot be set has no method.

// @spec WRITE-COLLECT-001
fn main() {
    let changes = mac_stat::Changes::new().file_id(1);
}
