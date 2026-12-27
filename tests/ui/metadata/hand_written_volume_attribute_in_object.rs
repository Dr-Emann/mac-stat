//! A hand-written selection for files and directories cannot request volume attributes.

// @spec META-SOUND-002, META-SOUND-004
enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    type Kind = mac_stat::__private::Objects;
    type Attributes = (mac_stat::volume::size, ());
}

fn main() {
    let _ = mac_stat::metadata("/", &mut mac_stat::MetadataBuffer::<Bad>::new());
}
