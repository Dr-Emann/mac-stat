use std::collections::HashSet;
use std::ffi::CStr;
use std::fmt::Debug;
use std::hash::Hash;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use mac_stat::__private::{AttributeReference, Value};
use mac_stat::types::{
    AccessMask, CapabilitySet, ExtendedFlags, ExtendedMountFlags, FileFlags, FileSystemId,
    MountFlags, MountStatus, ObjectType, SupportedAttributes, Timespec, UserAccess,
    VolumeCapabilities,
};
use mac_stat::{Attribute, common, directory, extended, file, volume};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

/// Decodes a reference placed at the start of a tail that is `tail` followed by nothing else.
fn decode<V: Value<Stored = AttributeReference> + ?Sized>(
    offset: i32,
    length: u32,
    slot: isize,
    tail: &[u8],
) -> Option<V::Output<'_>> {
    let mut bytes = offset.to_ne_bytes().to_vec();
    bytes.extend(length.to_ne_bytes());
    V::decode(
        AttributeReference::read_from_bytes(&bytes).unwrap(),
        slot,
        tail,
    )
}

// @spec CAT-VALUE-001, CAT-VALUE-008
#[test]
fn sized_values_are_copied_from_the_slot() {
    fn check<T: FromBytes + KnownLayout + Immutable + Copy + Debug + Eq + Hash>(value: T) {
        assert_eq!(T::decode(value, isize::MIN, &[1, 2]), Some(value));
    }
    check(7_u64);
    check([9_u8; 16]);
}

// @spec CAT-VALUE-002, CAT-VALUE-004
#[test]
fn strings_borrow_the_referenced_bytes() {
    let tail = *b"........name\0rest";
    let name = decode::<CStr>(8, 5, 0, &tail).unwrap();
    assert_eq!(name, c"name");
    assert_eq!(name.as_ptr().cast(), &raw const tail[8]);
    assert_eq!(decode::<CStr>(12, 5, -4, &tail), Some(c"name"));
}

// @spec CAT-VALUE-003
#[test]
fn bytes_borrow_exactly_the_referenced_bytes() {
    let tail = [0, 1, 2, 3, 4, 5];
    assert_eq!(decode::<[u8]>(2, 3, 0, &tail), Some(&tail[2..5]));
    assert_eq!(decode::<[u8]>(6, 0, 0, &tail), Some(&[][..]));
}

// @spec CAT-VALUE-005
#[test]
fn references_outside_the_variable_data_are_rejected() {
    let tail = *b"abc\0";
    let cases = [
        (0, 5, 0),
        (4, 1, 0),
        (5, 0, 0),
        (-1, 0, 0),
        (-1, 2, 0),
        (0, 1, -1),
        (0, u32::MAX, 0),
        (i32::MAX, u32::MAX, 0),
        (1, 1, isize::MAX),
        (-1, 1, isize::MIN),
    ];
    for (offset, length, slot) in cases {
        let case = (offset, length, slot);
        assert_eq!(
            decode::<[u8]>(offset, length, slot, &tail),
            None,
            "{case:?}"
        );
        assert_eq!(
            decode::<CStr>(offset, length, slot, &tail),
            None,
            "{case:?}"
        );
    }
}

// @spec CAT-VALUE-006
#[test]
fn strings_need_their_only_nul_at_the_end() {
    assert_eq!(decode::<CStr>(0, 3, 0, b"abc\0"), None);
    assert_eq!(decode::<CStr>(0, 4, 0, b"a\0b\0"), None);
    assert_eq!(decode::<CStr>(0, 0, 0, b"abc\0"), None);
    assert_eq!(decode::<CStr>(0, 1, 0, b"\0"), Some(c""));
}

fn keeps_every_bit<T: FromBytes + IntoBytes + Immutable>() {
    for byte in [0x00, 0xff, 0xa5] {
        let bytes = vec![byte; size_of::<T>()];
        let value = T::read_from_bytes(&bytes).unwrap();
        assert_eq!(value.as_bytes(), bytes, "{}", std::any::type_name::<T>());
    }
}

// @spec CAT-TYPE-001
#[test]
fn stored_types_accept_and_keep_any_bytes() {
    keeps_every_bit::<Timespec>();
    keeps_every_bit::<FileSystemId>();
    keeps_every_bit::<ObjectType>();
    keeps_every_bit::<AttributeReference>();
    keeps_every_bit::<VolumeCapabilities>();
    keeps_every_bit::<SupportedAttributes>();
    keeps_every_bit::<AccessMask>();
    keeps_every_bit::<FileFlags>();
    keeps_every_bit::<UserAccess>();
    keeps_every_bit::<MountStatus>();
    keeps_every_bit::<ExtendedFlags>();
    keeps_every_bit::<MountFlags>();
    keeps_every_bit::<ExtendedMountFlags>();
}

// @spec CAT-TYPE-002
#[test]
fn values_can_be_map_keys() {
    assert!(HashSet::from([ObjectType::VREG]).contains(&ObjectType::VREG));
}

// @spec CAT-TYPE-005
#[test]
fn unknown_object_types_print_their_code() {
    let unknown = ObjectType::read_from_bytes(4242_u32.as_bytes()).unwrap();
    assert!(format!("{unknown:?}").contains("4242"), "{unknown:?}");
}

// @spec CAT-TYPE-006, CAT-TYPE-007
#[test]
fn support_is_read_from_the_matching_field() {
    let none = [0_u32; 10];
    let fields = [
        common::file_id::BIT,
        volume::uuid::BIT,
        directory::entry_count::BIT,
        file::data_length::BIT,
        extended::clone_id::BIT,
    ];
    for (index, bit) in fields.into_iter().enumerate() {
        for native in [false, true] {
            let mut words = none;
            words[index + if native { 5 } else { 0 }] = bit;
            let supported = SupportedAttributes::read_from_bytes(words.as_bytes()).unwrap();
            let answers = [
                (
                    supported.supports::<common::file_id>(),
                    supported.supports_natively::<common::file_id>(),
                ),
                (
                    supported.supports::<volume::uuid>(),
                    supported.supports_natively::<volume::uuid>(),
                ),
                (
                    supported.supports::<directory::entry_count>(),
                    supported.supports_natively::<directory::entry_count>(),
                ),
                (
                    supported.supports::<file::data_length>(),
                    supported.supports_natively::<file::data_length>(),
                ),
                (
                    supported.supports::<extended::clone_id>(),
                    supported.supports_natively::<extended::clone_id>(),
                ),
            ];
            for (other, answer) in answers.into_iter().enumerate() {
                let expected = (other == index && !native, other == index && native);
                assert_eq!(
                    answer, expected,
                    "field {index}, attribute {other}, native {native}"
                );
            }
        }
    }
}

// @spec CAT-TYPE-011
#[test]
fn times_order_by_seconds_then_nanoseconds() {
    let time = |seconds, nanoseconds| Timespec {
        seconds,
        nanoseconds,
    };
    assert!(time(1, 999) < time(2, 0));
    assert!(time(2, 0) < time(2, 1));
    assert!(time(-1, 0) < time(0, 0));
}

// @spec CAT-TYPE-014, CAT-TYPE-016
#[test]
fn times_convert_to_and_from_system_time() {
    let after = |seconds, nanoseconds| UNIX_EPOCH + Duration::new(seconds, nanoseconds);
    let before = |seconds, nanoseconds| UNIX_EPOCH - Duration::new(seconds, nanoseconds);
    let limit = i64::MAX.unsigned_abs();
    for (seconds, nanoseconds, expected) in [
        (0, 0, UNIX_EPOCH),
        (5, 999_999_999, after(5, 999_999_999)),
        (-1, 0, before(1, 0)),
        (-1, 999_999_999, before(0, 1)),
        (-2, 500_000_000, before(1, 500_000_000)),
        (i64::MAX, 999_999_999, after(limit, 999_999_999)),
        (i64::MIN, 0, before(limit + 1, 0)),
        (i64::MIN, 1, before(limit, 999_999_999)),
    ] {
        let time = Timespec {
            seconds,
            nanoseconds,
        };
        assert_eq!(SystemTime::from(time), expected, "{time:?}");
        assert_eq!(Timespec::from(expected), time);
    }
}

// @spec CAT-TYPE-014, CAT-TYPE-015
#[test]
fn any_nanoseconds_are_added_to_the_seconds() {
    for (from, to) in [
        ((0, -100_000_000), (-1, 900_000_000)),
        ((5, 1_000_000_000), (6, 0)),
        ((-5, 1_500_000_000), (-4, 500_000_000)),
        ((0, i64::MAX), (9_223_372_036, 854_775_807)),
        ((0, i64::MIN), (-9_223_372_037, 145_224_192)),
        ((i64::MAX, 1_000_000_005), (i64::MAX, 5)),
        ((i64::MIN, -1), (i64::MIN, 999_999_999)),
    ] {
        let [from, to] = [from, to].map(|(seconds, nanoseconds)| Timespec {
            seconds,
            nanoseconds,
        });
        assert_eq!(Timespec::from(SystemTime::from(from)), to, "{from:?}");
    }
}

// @spec CAT-TYPE-012
#[test]
fn default_capabilities_and_support_are_empty() {
    let VolumeCapabilities {
        capabilities,
        valid,
    } = VolumeCapabilities::default();
    assert_eq!(capabilities, CapabilitySet::default());
    assert_eq!(valid, CapabilitySet::default());
    assert!(capabilities.as_bytes().iter().all(|byte| *byte == 0));
    assert!(
        SupportedAttributes::default()
            .as_bytes()
            .iter()
            .all(|byte| *byte == 0)
    );
}
