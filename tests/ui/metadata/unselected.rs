//! An attribute that is not selected cannot be read.

// @spec META-GET-003
mac_stat::selection! { struct Entry { common { file_id } file { data_length } } }

fn read(entry: mac_stat::Metadata<'_, Entry>) {
    entry.name();
    entry.name_bytes();
}

fn main() {}
