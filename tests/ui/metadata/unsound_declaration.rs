//! A hand-written `Declaration` whose byte-array sizes do not match its attributes
//! cannot be used to read, even without `unsafe`.

// @spec META-SOUND-001, META-SOUND-002
enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: mac_stat::__private::Kind = mac_stat::__private::Kind::Objects;
    type Common = [u8; 0];
    type Directory = [u8; 0];
    type File = [u8; 0];
    type Largest = [u8; 0];
    type Attributes = (mac_stat::common::name, ());
}

fn main() {
    let mut buffer = mac_stat::Buffer::<Bad>::new();
    let _ = buffer.read("Cargo.toml");
}
