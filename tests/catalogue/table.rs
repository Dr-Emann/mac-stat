use mac_stat::__private::Value;
use mac_stat::{Attribute, Section};

#[derive(Clone, Copy)]
pub enum Slot {
    Fixed,
    Reference,
}

pub struct Row {
    pub section: Section,
    pub name: &'static str,
    pub constant: &'static str,
    pub bit: u32,
    pub size: usize,
    pub slot: Slot,
    pub settable: bool,
}

macro_rules! collect_rows {
    ({ $rows:ident } $($section:ident {
        $($(#[$meta:meta])* $name:ident: $constant:ident => $value:ty [$($mark:ident)*];)*
    })*) => {
        $($(
            {
                type Marker = mac_stat::$section::$name;
                type Stored = <<Marker as Attribute>::Value as Value>::Stored;
                let marks: &[&str] = &[$(stringify!($mark)),*];
                $rows.push(Row {
                    section: Marker::SECTION,
                    name: Marker::NAME,
                    constant: stringify!($constant),
                    bit: Marker::BIT,
                    size: size_of::<Stored>(),
                    slot: if std::any::type_name::<Stored>().ends_with("AttributeReference") {
                        Slot::Reference
                    } else {
                        Slot::Fixed
                    },
                    settable: marks.contains(&"settable"),
                });
            }
        )*)*
    };
}

// @spec CAT-TABLE-006, CAT-MARK-001
pub fn rows() -> Vec<Row> {
    let mut rows = Vec::new();
    mac_stat::__private::catalogue!(collect_rows! { rows });
    rows
}

// @spec CAT-MARK-002
#[test]
fn importing_a_marker_leaves_its_name_free() {
    use mac_stat::common::name;
    let bit = name::BIT;
    let name = "a variable";
    assert_eq!((bit, name), (1, "a variable"));
}
