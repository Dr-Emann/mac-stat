//! An attribute that is not declared cannot be read.

// @spec META-GET-003
mac_stat::metadata! { struct Entry { common { file_id } file { data_length } } }

fn read(entry: mac_stat::Metadata<'_, Entry>) {
    entry.name();
}

fn main() {}
