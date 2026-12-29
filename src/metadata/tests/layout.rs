//! Compares the layout of selections with what they request.

use zerocopy::FromZeros;

use super::kernel::{directory, single};
use crate::catalogue::constants::{ATTR_CMN_ERROR, ATTR_CMN_RETURNED_ATTRS, ATTR_VOL_INFO};
use crate::catalogue::table;
use crate::catalogue::types::AttributeSet;
use crate::catalogue::value::AttributeReference;
use crate::metadata::layout::{MaxRecordStorage, requested, selected};
use crate::metadata::selection::{Kind, Objects, SelectionKind};
use crate::metadata::slots::{self, Holds};
use crate::{Attribute, Selection, common, extended, file, selection, volume};

macro_rules! define_attributes_with_slots {
    ($($section:ident $variant:ident {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt $marks:tt $(data: $bound:ident)?;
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

// @spec CAT-TABLE-006
table::catalogue!(define_attributes_with_slots);

fn check_slots<S: Selection>() {
    let mut expected = selected::<S>();
    if S::Kind::KIND == Kind::Objects {
        expected.common |= common::object_type::BIT;
    }
    assert_eq!(attributes_with_slots::<S>(), expected);

    expected.common |= ATTR_CMN_RETURNED_ATTRS;
    match S::Kind::KIND {
        Kind::Objects => expected.common |= ATTR_CMN_ERROR,
        Kind::Volumes => expected.volume |= ATTR_VOL_INFO,
    }
    assert_eq!(requested::<S>(), expected);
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
fn the_request_matches_the_slots_and_control_bits() {
    check_slots::<Nothing>();
    check_slots::<Mixed>();
    check_slots::<Disk>();
    check_slots::<Repeated>();
}

// @spec META-DECL-002, META-DECL-011, META-LAYOUT-002
#[test]
fn an_empty_volume_section_selects_volumes_in_either_order() {
    selection! { struct First { volume {} common { device_id } } }
    selection! { struct Last { common { device_id } volume {} } }

    fn request<S: crate::DescribesVolumes>() -> AttributeSet {
        requested::<S>()
    }
    assert_eq!(request::<First>(), request::<Last>());
    assert_eq!(request::<First>().volume, ATTR_VOL_INFO);
}

// @spec META-LAYOUT-005
#[test]
fn record_size_uses_the_selected_attributes_variable_length_data_bounds() {
    selection! {
        struct ObjectData {
            common { name, access_control_list }
            extended { relative_path }
        }
    }
    selection! { struct EmptyVolume { volume {} } }
    selection! { struct VolumeData { volume { name, file_system_type_name } } }

    let reference_size = size_of::<AttributeReference>();
    let object_data = common::name::LARGEST_DATA.next_multiple_of(4)
        + common::access_control_list::LARGEST_DATA.next_multiple_of(4)
        + extended::relative_path::LARGEST_DATA.next_multiple_of(4);
    assert_eq!(
        size_of::<MaxRecordStorage<ObjectData>>(),
        size_of::<MaxRecordStorage<Nothing>>() + 3 * reference_size + object_data,
    );

    let volume_data = volume::name::LARGEST_DATA.next_multiple_of(4)
        + volume::file_system_type_name::LARGEST_DATA.next_multiple_of(4);
    assert_eq!(
        size_of::<MaxRecordStorage<VolumeData>>(),
        size_of::<MaxRecordStorage<EmptyVolume>>() + 2 * reference_size + volume_data,
    );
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
    assert_eq!(
        size_of::<MaxRecordStorage<Repeated>>(),
        size_of::<MaxRecordStorage<Once>>()
    );
    let path = directory("repeated").join("file.txt");
    let mut once = single::<Once>(&path);
    let mut repeated = single::<Repeated>(&path);
    assert_eq!(repeated.bytes, once.bytes);
    assert_eq!(
        format!("{:?}", repeated.check::<Repeated>().unwrap()),
        format!("{:?}", once.check::<Once>().unwrap()),
    );
}
