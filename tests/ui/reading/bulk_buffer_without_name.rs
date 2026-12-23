//! A buffer for bulk reads needs a selection that can be used for them.

// @spec READ-BULK-001
mac_stat::selection! { struct Entry { common { file_id } } }

fn main() {
    let buffer = mac_stat::BulkBuffer::<Entry>::new();
}
