use std::fmt::Debug;

use bitflags::Flags;
use mac_stat::types::{
    AccessMask, ExtendedFlags, ExtendedMountFlags, FileFlags, FormatCapabilities,
    InterfaceCapabilities, MountFlags, MountStatus, UserAccess,
};
use zerocopy::{FromBytes, Immutable, IntoBytes};

fn check_unknown_bits<F: Flags + FromBytes + IntoBytes + Immutable + Debug + Copy + Default>(
    name: &str,
) {
    let ones = vec![0xff; size_of::<F>()];
    let value = F::read_from_bytes(&ones).unwrap();
    assert_eq!(value.as_bytes(), ones);
    let text = format!("{value:?}");
    assert!(
        text.starts_with(&format!("{name}(")) && text.contains("0x"),
        "{text}"
    );
    for flag in F::FLAGS {
        assert!(text.contains(flag.name()), "{text}");
        // The flag without a name stands for every other bit.
        if !flag.name().is_empty() {
            let bytes = flag.value().as_bytes();
            let bits: u32 = bytes.iter().map(|byte| byte.count_ones()).sum();
            assert_eq!(bits, 1, "{}", flag.name());
        }
    }
    assert_eq!(format!("{:?}", F::empty()), format!("{name}(0x0)"));
    assert!(F::default().is_empty());
}

// @spec CAT-FLAG-002, CAT-FLAG-003, CAT-FLAG-004, CAT-FLAG-005, CAT-FLAG-006, CAT-TYPE-012
#[test]
fn unknown_bits_are_kept_and_printed() {
    check_unknown_bits::<FileFlags>("FileFlags");
    check_unknown_bits::<AccessMask>("AccessMask");
    check_unknown_bits::<UserAccess>("UserAccess");
    check_unknown_bits::<MountStatus>("MountStatus");
    check_unknown_bits::<ExtendedFlags>("ExtendedFlags");
    check_unknown_bits::<MountFlags>("MountFlags");
    check_unknown_bits::<ExtendedMountFlags>("ExtendedMountFlags");
    check_unknown_bits::<FormatCapabilities>("FormatCapabilities");
    check_unknown_bits::<InterfaceCapabilities>("InterfaceCapabilities");

    let flags = FileFlags::UF_HIDDEN | FileFlags::from_bits_retain(0x0200_0000);
    assert_eq!(format!("{flags:?}"), "FileFlags(UF_HIDDEN | 0x2000000)");
    assert_eq!((flags & !FileFlags::UF_HIDDEN).bits(), 0x0200_0000);
}

// @spec CAT-FLAG-007
#[test]
fn accessperms_leaves_only_the_permissions() {
    let mask = AccessMask::from_bits_retain(0o100_644);
    let expected =
        AccessMask::S_IRUSR | AccessMask::S_IWUSR | AccessMask::S_IRGRP | AccessMask::S_IROTH;
    assert_eq!(mask & AccessMask::ACCESSPERMS, expected);
    assert_eq!(AccessMask::ACCESSPERMS.bits(), 0o777);
    assert!(!format!("{:?}", AccessMask::ACCESSPERMS).contains("ACCESSPERMS"));
}
