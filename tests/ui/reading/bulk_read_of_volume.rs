//! A hand-written volume selection cannot be read in bulk by claiming to describe objects.

// @spec READ-REQ-001, META-SOUND-008
enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    type Kind = mac_stat::__private::Volumes;
    type Attributes = (mac_stat::common::device_id, ());
}
impl mac_stat::DescribesObjects for Bad {}
impl mac_stat::Selects<mac_stat::common::name> for Bad {}

fn main() {
    let directory = std::fs::File::open("/").unwrap();
    let mut buffer = mac_stat::BulkBuffer::<Bad>::new();
    let _ = mac_stat::read_directory(&directory, &mut buffer).next_batch().is_ok();
}
