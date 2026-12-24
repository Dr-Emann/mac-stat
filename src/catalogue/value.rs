use std::ffi::CStr;
use std::fmt::Debug;
use std::hash::Hash;

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use super::constants::{LARGEST_ACCESS_CONTROL_LIST, LONGEST_PATH};
use super::rows::SlotKind;

/// What an attribute holds, which decides both its slot in the kernel's buffer and what its
/// accessor returns.
// @spec CAT-TYPE-001, CAT-TYPE-002
pub trait Value {
    /// The type occupying the attribute's slot.
    type Stored: FromBytes + KnownLayout + Immutable + Copy + Debug + Eq + Hash;
    /// Whether the slot holds the value or a reference to it.
    const SLOT_KIND: SlotKind;
    /// The largest size of the data a reference leads to, in bytes, or zero if there is none.
    const LARGEST_DATA: usize;
    /// The type an accessor returns.
    type Output<'a>;

    /// Converts the contents of a slot to the value it describes.
    ///
    /// `slot` is the position of the slot relative to the start of `variable`, which is the part
    /// of the entry that holds variable-length data.
    ///
    /// Returns [`None`] if the slot refers to bytes outside `variable`, or to a malformed string.
    fn decode<'a>(
        stored: Self::Stored,
        slot: isize,
        variable: &'a [u8],
    ) -> Option<Self::Output<'a>>;
}

macro_rules! sized_values {
    ($($value:ty),* $(,)?) => {
        $(impl $crate::catalogue::value::Value for $value {
            type Stored = $value;
            type Output<'a> = $value;
            const SLOT_KIND: $crate::catalogue::rows::SlotKind =
                $crate::catalogue::rows::SlotKind::Value;
            const LARGEST_DATA: usize = 0;

            #[inline]
            fn decode(stored: $value, _: isize, _: &[u8]) -> Option<$value> {
                Some(stored)
            }
        })*
    };
}
pub(crate) use sized_values;

// @spec CAT-VALUE-001
sized_values!(i32, u32, i64, u64, [u8; 16], [u8; 32]);

/// The position of variable-length data, relative to the start of this reference.
// @spec CAT-TYPE-009
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, FromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
pub struct AttributeReference {
    offset: i32,
    length: u32,
}

// @spec CAT-VALUE-003, CAT-VALUE-004, CAT-VALUE-005
impl Value for [u8] {
    type Stored = AttributeReference;
    type Output<'a> = &'a [u8];
    const SLOT_KIND: SlotKind = SlotKind::Reference;
    // An access control list is the only value of this type.
    const LARGEST_DATA: usize = LARGEST_ACCESS_CONTROL_LIST;

    #[inline]
    fn decode(stored: AttributeReference, slot: isize, variable: &[u8]) -> Option<&[u8]> {
        let AttributeReference { offset, length } = stored;
        let start = slot.checked_add(isize::try_from(offset).ok()?)?;
        let start = usize::try_from(start).ok()?;
        let end = start.checked_add(usize::try_from(length).ok()?)?;
        variable.get(start..end)
    }
}

// @spec CAT-VALUE-002, CAT-VALUE-006
impl Value for CStr {
    type Stored = AttributeReference;
    type Output<'a> = &'a CStr;
    const SLOT_KIND: SlotKind = SlotKind::Reference;
    // Longer than the limit for a name.
    const LARGEST_DATA: usize = LONGEST_PATH;

    #[inline]
    fn decode(stored: AttributeReference, slot: isize, variable: &[u8]) -> Option<&CStr> {
        let bytes = <[u8]>::decode(stored, slot, variable)?;
        CStr::from_bytes_with_nul(bytes).ok()
    }
}
