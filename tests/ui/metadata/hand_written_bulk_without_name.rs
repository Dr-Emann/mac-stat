//! A hand-written selection cannot be used for bulk reads by claiming to include a `name` it does not list.

// @spec META-SOUND-008
enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    type Kind = mac_stat::__private::Objects;
    type Attributes = (mac_stat::common::file_id, ());
}
impl mac_stat::DescribesObjects for Bad {}
impl mac_stat::Selects<mac_stat::common::name> for Bad {}

fn main() {
    let directory = std::fs::File::open("/").unwrap();
    let mut buffer = mac_stat::BulkBuffer::<Bad>::new();
    let _ = mac_stat::read_directory(&directory, &mut buffer).next_batch().is_ok();
}
