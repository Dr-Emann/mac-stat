use super::constants::LARGEST_ACCESS_CONTROL_LIST;
use super::if_settable;
use super::rows::Access;
use crate::{Attribute, common, extended, volume};

macro_rules! access {
    ($($mark:ident)*) => {
        if_settable!([$($mark)*] { Access::Settable } { Access::ReadOnly })
    };
}

// @spec CAT-TABLE-016
#[test]
fn an_attribute_is_settable_wherever_the_mark_is() {
    assert_eq!(access!(settable), Access::Settable);
    assert_eq!(access!(settable bulk volumes), Access::Settable);
    assert_eq!(access!(bulk settable volumes), Access::Settable);
    assert_eq!(access!(bulk volumes settable), Access::Settable);
}

#[test]
fn an_attribute_without_the_mark_is_read_only() {
    assert_eq!(access!(), Access::ReadOnly);
    assert_eq!(access!(bulk volumes), Access::ReadOnly);
}

// @spec CAT-TABLE-012
#[test]
fn attributes_report_their_variable_length_data_bounds() {
    assert_eq!(<common::name as Attribute>::LARGEST_DATA, 766);
    assert_eq!(
        <extended::relative_path as Attribute>::LARGEST_DATA,
        libc::PATH_MAX as usize,
    );
    assert_eq!(<volume::name as Attribute>::LARGEST_DATA, 256);
    assert_eq!(
        <volume::file_system_type_name as Attribute>::LARGEST_DATA,
        16,
    );
    assert_eq!(
        <common::access_control_list as Attribute>::LARGEST_DATA,
        LARGEST_ACCESS_CONTROL_LIST,
    );
    assert_eq!(<common::file_id as Attribute>::LARGEST_DATA, 0);
}
