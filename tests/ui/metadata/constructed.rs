//! A selection has no values.

// @spec META-DECL-004
mac_stat::selection! { struct Entry { common { file_id } file { data_length } } }

fn main() {
    let entry = Entry {};
}
