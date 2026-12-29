use super::constants::LARGEST_ACCESS_CONTROL_LIST;
use super::table::if_marked;
use crate::{Attribute, common, extended, volume};

// @spec CAT-TABLE-016
#[test]
fn marks_are_independent_of_their_position() {
    macro_rules! check {
        ($mark:ident $other:ident $last:ident) => {
            assert!(if_marked!($mark [$mark] { true } { false }));
            assert!(if_marked!($mark [$mark $other $last] { true } { false }));
            assert!(if_marked!($mark [$other $mark $last] { true } { false }));
            assert!(if_marked!($mark [$other $last $mark] { true } { false }));
            assert!(if_marked!($mark [$other $last] { false } { true }));
            assert!(if_marked!($mark [] { false } { true }));
        };
    }

    check!(settable bulk volumes);
    check!(bulk volumes settable);
    check!(volumes settable bulk);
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
