use std::error::Error;
use std::{fmt, io};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unalign};

use super::layout::{common_bits_before, require_valid_selection, selected};
use super::selection::{Kind, Selection, SelectionKind};
use super::slots::{directory, extended, file, volume};
use super::{Metadata, Record};
use crate::catalogue::constants::{ATTR_CMN_ERROR, ATTR_CMN_RETURNED_ATTRS};
use crate::catalogue::types::AttributeSet;
use crate::common;
use crate::types::ObjectType;

/// The error for a record that does not have the layout its type expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LayoutMismatch;

impl fmt::Display for LayoutMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the attributes returned by the system do not have the expected layout")
    }
}

impl Error for LayoutMismatch {}

impl From<LayoutMismatch> for io::Error {
    fn from(error: LayoutMismatch) -> Self {
        Self::new(io::ErrorKind::InvalidData, error)
    }
}

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
struct Header {
    length: Unalign<u32>,
    returned: Unalign<AttributeSet>,
}

/// Checks the bytes of a record returned for a request for `S`'s attributes.
///
/// Replaces the kernel's report in the header with the present set after validating it.
// @spec META-CHECK-001, META-CHECK-002, META-CHECK-005, META-CHECK-006, META-CHECK-010, META-SOUND-002
pub(crate) fn check<S: Selection>(bytes: &mut [u8]) -> Result<Metadata<'_, S>, LayoutMismatch> {
    const { require_valid_selection::<S>() };
    let length = bytes.len();
    let Ok((header, _)) = Header::mut_from_prefix(bytes) else {
        return Err(LayoutMismatch);
    };
    if usize::try_from(header.length.get()) != Ok(length) {
        return Err(LayoutMismatch);
    }
    let returned = header.returned.get();
    if S::Kind::KIND == Kind::Objects
        && !returned.contains::<common::object_type>()
        && returned.directory | returned.file | returned.extended != 0
    {
        return Err(LayoutMismatch);
    }
    header.returned.set(present::<S>(returned));

    let Ok(record) = Record::<S>::ref_from_bytes(bytes) else {
        return Err(LayoutMismatch);
    };
    let slots_end = record.slots_end();
    if record.tail_after_common.len() < slots_end {
        return Err(LayoutMismatch);
    }
    Ok(Metadata { record, slots_end })
}

/// Derives the present set from the kernel's report.
///
/// A record missing Finder information may also be missing its slot, so later attributes may not
/// be at the positions the request specifies.
// @spec META-CHECK-003, META-CHECK-004
fn present<S: Selection>(returned: AttributeSet) -> AttributeSet {
    if !selected::<S>().contains::<common::finder_info>()
        || returned.contains::<common::finder_info>()
    {
        return returned;
    }
    let kept = const {
        common_bits_before::<common::finder_info>() | ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_ERROR
    };
    AttributeSet {
        common: returned.common & kept,
        ..AttributeSet::EMPTY
    }
}

impl<S: Selection> Record<S> {
    /// Returns the position of the end of the last slot, relative to the end of the common section.
    fn slots_end(&self) -> usize {
        match S::Kind::KIND {
            Kind::Volumes => return size_of::<volume::Slots<S>>(),
            Kind::Objects => {}
        }
        let Some(object_type) = self.object_type() else {
            return 0;
        };
        let first = if object_type == ObjectType::VDIR {
            size_of::<directory::Slots<S>>()
        } else {
            size_of::<file::Slots<S>>()
        };
        first + size_of::<extended::Slots<S>>()
    }
}
