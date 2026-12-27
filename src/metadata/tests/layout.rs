//! Compares the layout of selections with what they request.

use zerocopy::FromZeros;

use super::kernel::{directory, single};
use crate::catalogue::constants::{ATTR_CMN_ERROR, ATTR_CMN_RETURNED_ATTRS, ATTR_VOL_INFO};
use crate::catalogue::table;
use crate::catalogue::types::AttributeSet;
use crate::metadata::layout::{Largest, requested};
use crate::metadata::selection::{AttributeList, Objects, SelectionKind};
use crate::metadata::slots::{self, Holds};
use crate::{Attribute, Selection, common, file, selection};

macro_rules! define_attributes_with_slots {
    ({} $($section:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt [$($mark:ident)*];
        )*
    })*) => {
        fn attributes_with_slots<S: Selection>() -> AttributeSet {
            let mut set = AttributeSet::EMPTY;
            $(
                let slots = slots::$section::Slots::<S>::new_zeroed();
                $(if Holds::<crate::$section::$name>::stored(&slots).is_some() {
                    set.$section |= crate::$section::$name::BIT;
                })*
            )*
            set
        }
    };
}

table::catalogue!(define_attributes_with_slots! {});

fn check_slots<S: Selection>() {
    let expected = <S::Kind as SelectionKind>::Requested::<S::Attributes>::SET;
    let mut set = requested::<S>();
    set.common &= !(ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_ERROR);
    set.volume &= !ATTR_VOL_INFO;
    assert_eq!(set, expected);
    assert_eq!(attributes_with_slots::<S>(), expected);
}

selection! { struct Nothing {} }

selection! {
    struct Mixed {
        common { name, file_id, data_protection_class }
        directory { link_count, data_length }
        file { io_block_size }
        extended { relative_path, clone_reference_count }
    }
}

selection! {
    struct Disk {
        common { device_id, user_access }
        volume { file_system_type, name, owner }
    }
}

// @spec META-LAYOUT-001, META-LAYOUT-002, META-LAYOUT-007, META-SOUND-006
#[test]
fn exactly_the_requested_attributes_have_slots() {
    check_slots::<Nothing>();
    check_slots::<Mixed>();
    check_slots::<Disk>();
    check_slots::<Repeated>();
}

selection! {
    struct Once {
        common { object_type, file_id }
        file { data_length }
    }
}

enum Repeated {}

impl Selection for Repeated {
    const NAME: &'static str = Once::NAME;
    type Kind = Objects;
    type Attributes = (
        common::file_id,
        (
            common::object_type,
            (file::data_length, (common::file_id, ())),
        ),
    );
}

// @spec META-LAYOUT-005, META-LAYOUT-008
#[test]
fn listing_an_attribute_twice_makes_no_difference() {
    assert_eq!(size_of::<Largest<Repeated>>(), size_of::<Largest<Once>>());
    let path = directory("repeated").join("file.txt");
    let mut once = single::<Once>(&path);
    let mut repeated = single::<Repeated>(&path);
    assert_eq!(repeated.bytes, once.bytes);
    assert_eq!(
        format!("{:?}", repeated.check::<Repeated>().unwrap()),
        format!("{:?}", once.check::<Once>().unwrap()),
    );
}
