//! A type that declares a path cannot be used for bulk reads.

// @spec META-DECL-007
mac_stat::metadata! { struct Entry { common { name, full_path } } }

fn bulk<D: mac_stat::BulkReadable>() {}

fn main() {
    bulk::<Entry>();
}
