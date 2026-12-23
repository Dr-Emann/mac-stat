//! A volume selection has no `file` section.

// @spec META-VIEW-005
mac_stat::selection! { struct Disk { volume { size } } }

fn read(disk: mac_stat::Metadata<'_, Disk>) {
    disk.file();
}

fn main() {}
