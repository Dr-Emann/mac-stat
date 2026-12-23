//! A hand-written `Selection` whose byte-array sizes do not match its attributes
//! cannot be used to read, even without `unsafe`.

// @spec META-SOUND-001, META-SOUND-002
enum Bad {}
impl mac_stat::Selection for Bad {
    const NAME: &'static str = "Bad";
    const KIND: mac_stat::__private::Kind = mac_stat::__private::Kind::Objects;
    type Common = [u8; 0];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [u8; 0];
    type Attributes = (mac_stat::common::name, ());
}

fn main() {
    let mut buffer = mac_stat::MetadataBuffer::<Bad>::new();
    let _ = mac_stat::metadata("Cargo.toml", &mut buffer);
}
