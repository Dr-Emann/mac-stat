//! A hand-written volume type cannot be read in bulk by claiming to describe objects.

// @spec READ-REQ-001, META-SOUND-008
use mac_stat::__private::{AttributeList, AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Volumes;
type Attributes = (mac_stat::common::device_id, ());
const DECLARED: AttributeSet = <Attributes as AttributeList>::SET;

enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(DECLARED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [u8; largest_entry(DECLARED, KIND)];
    type Attributes = Attributes;
}
impl mac_stat::DescribesObjects for Bad {}
impl mac_stat::Declares<mac_stat::common::name> for Bad {}

fn main() {
    let directory = std::fs::File::open("/").unwrap();
    let mut buffer = mac_stat::BulkBuffer::<Bad>::new();
    let _ = buffer.read_directory(&directory).next_batch().is_ok();
}
