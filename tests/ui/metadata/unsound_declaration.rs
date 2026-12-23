//! A hand-written `Declaration` whose byte-array sizes do not match its attributes
//! cannot be used to read, even without `unsafe`.

// @spec META-SOUND-001, META-SOUND-002
enum Bad {}
impl mac_stat::Declaration for Bad {
    const NAME: &'static str = "Bad";
    const KIND: mac_stat::__private::Kind = mac_stat::__private::Kind::Objects;
    const DECLARED: mac_stat::__private::AttributeSet =
        mac_stat::__private::AttributeSet::EMPTY.with::<mac_stat::common::name>();
    type Common = [u8; 0];
    type Largest = [u8; 0];
    type Attributes = ();
}

fn main() {
    let mut buffer = mac_stat::Buffer::<Bad>::new();
    let _ = buffer.read("Cargo.toml");
}
