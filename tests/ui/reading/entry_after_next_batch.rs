//! An entry cannot be used after the next batch overwrites its buffer.

// @spec READ-BULK-005
mac_stat::selection! { struct Entry { common { name } } }

fn main() {
    let directory = std::fs::File::open("/").unwrap();
    let mut buffer = mac_stat::BulkBuffer::<Entry>::new();
    let mut batches = mac_stat::read_directory(&directory, &mut buffer);
    let first = batches
        .next_batch()
        .unwrap()
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let second = batches.next_batch().unwrap();
    first.name();
}
