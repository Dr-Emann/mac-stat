//! A selection that does not include `name` cannot be used for bulk reads.

// @spec META-DECL-008
mac_stat::selection! { struct Entry { common { file_id } file { data_length } } }

fn bulk<D: mac_stat::BulkReadable>() {}

fn main() {
    bulk::<Entry>();
}
