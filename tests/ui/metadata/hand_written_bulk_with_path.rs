//! A hand-written selection that includes a path cannot be used for bulk reads, where the kernel can leave
//! out the path's slot.

// @spec META-DECL-007, META-SOUND-006
use mac_stat::__private::{AttributeList, AttributeSet, Kind, common_size, largest_entry};

const KIND: Kind = Kind::Objects;
type Attributes = (mac_stat::common::name, (mac_stat::common::full_path, ()));
const SELECTED: AttributeSet = <Attributes as AttributeList>::SET;

enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    const KIND: Kind = KIND;
    type Common = [u8; common_size(SELECTED, KIND)];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [u8; largest_entry(SELECTED, KIND)];
    type Attributes = Attributes;
}
impl mac_stat::DescribesObjects for Bad {}
impl mac_stat::Selects<mac_stat::common::name> for Bad {}

fn main() {
    let directory = std::fs::File::open("/").unwrap();
    let mut buffer = mac_stat::BulkBuffer::<Bad>::new();
    let _ = mac_stat::read_directory(&directory, &mut buffer).next_batch().is_ok();
}
