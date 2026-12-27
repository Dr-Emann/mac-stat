//! A hand-written volume selection cannot request the common `name`, which could panic the kernel.

// @spec META-SOUND-002, META-SOUND-004
enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    type Kind = mac_stat::__private::Volumes;
    type Attributes = (mac_stat::common::name, ());
}

fn main() {
    let _ = mac_stat::metadata("/", &mut mac_stat::MetadataBuffer::<Bad>::new());
}
