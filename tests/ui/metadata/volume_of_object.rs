//! A type for files and directories has no `volume` section.

// @spec META-VIEW-005
mac_stat::metadata! { struct Entry { common { file_id } file { data_length } } }

fn read(entry: mac_stat::Metadata<'_, Entry>) {
    entry.volume();
}

fn main() {}
