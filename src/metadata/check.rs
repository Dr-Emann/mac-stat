use std::error::Error;
use std::{fmt, io};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unalign};

use super::layout::{
    can_request, common_bits_before, common_size, directory_size, file_size, largest_entry,
    section_size, selected,
};
use super::selection::{Kind, Selection};
use super::{Buffer, Metadata};
use crate::catalogue::constants::{ATTR_CMN_ERROR, ATTR_CMN_RETURNED_ATTRS};
use crate::catalogue::types::AttributeSet;
use crate::types::ObjectType;
use crate::{Attribute, Section, common};

/// The kind of call an entry came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReadKind {
    /// A read of one object or volume.
    Single,
    /// A read of a directory's entries.
    Bulk,
}

/// The error for an entry that does not have the layout its type expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mismatch;

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the attributes returned by the system do not have the expected layout")
    }
}

impl Error for Mismatch {}

impl From<Mismatch> for io::Error {
    fn from(mismatch: Mismatch) -> Self {
        Self::new(io::ErrorKind::InvalidData, mismatch)
    }
}

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
struct Header {
    length: Unalign<u32>,
    returned: Unalign<AttributeSet>,
}

/// Holds constants that evaluate only if a selection can be used to read.
///
/// The blanket implementation cannot be overridden by another crate, so the check holds for a
/// hand-written `Selection` as much as for the one `selection!` writes, and needs no `unsafe`.
// @spec META-SOUND-001, META-SOUND-004, META-SOUND-008, CAT-SAFE-001
pub(super) trait SelectionChecked {
    /// Evaluates only if the selection requests attributes its kind can have, and its
    /// types have the sizes to match them.
    const OK: ();
    /// Evaluates only if the selection has what every bulk read needs.
    const OK_IN_BULK: ();
}

impl<S: Selection> SelectionChecked for S {
    const OK: () = {
        assert!(
            can_request(selected::<S>(), S::KIND),
            "the selection requests an attribute that this kind of selection cannot have",
        );
        assert!(
            size_of::<S::Common>() == common_size(selected::<S>(), S::KIND),
            "the selection's common-section type has the wrong size for its attributes",
        );
        assert!(
            size_of::<S::Directory>() == directory_size(selected::<S>()),
            "the selection's directory-section type has the wrong size for its attributes",
        );
        assert!(
            size_of::<S::File>() == file_size(selected::<S>()),
            "the selection's file-section type has the wrong size for its attributes",
        );
        assert!(
            size_of::<S::Largest>() == largest_entry(selected::<S>(), S::KIND),
            "the selection's largest-entry type has the wrong size for its attributes",
        );
    };

    const OK_IN_BULK: () = {
        match S::KIND {
            Kind::Objects => {}
            Kind::Volumes => {
                panic!("a selection that describes volumes cannot be used for bulk reads")
            }
        }
        assert!(
            selected::<S>().common & common::name::BIT != 0,
            "a selection for bulk reads must include `name`",
        );
    };
}

/// Checks the bytes of an entry returned for a request for `S`'s attributes.
///
/// Attributes whose position is unknown are removed from the entry's returned set.
// @spec META-CHECK-001, META-CHECK-002, META-CHECK-005, META-CHECK-006, META-CHECK-010, META-SOUND-002
pub(crate) fn check<S: Selection>(
    bytes: &mut [u8],
    read: ReadKind,
) -> Result<Metadata<'_, S>, Mismatch> {
    let () = <S as SelectionChecked>::OK;
    let length = bytes.len();
    let Ok((header, _)) = Header::mut_from_prefix(bytes) else {
        return Err(Mismatch);
    };
    if usize::try_from(header.length.get()) != Ok(length) {
        return Err(Mismatch);
    }
    header
        .returned
        .set(locatable::<S>(header.returned.get(), read));

    let Ok(buffer) = Buffer::<S>::ref_from_bytes(bytes) else {
        return Err(Mismatch);
    };
    // Reading the object type does not depend on where the slots end.
    let slots_end = slots_end(Metadata {
        buffer,
        slots_end: 0,
    })?;
    if buffer.variable.len() < slots_end {
        return Err(Mismatch);
    }
    Ok(Metadata { buffer, slots_end })
}

/// Returns the returned attributes whose position is known.
///
/// A single read that does not return Finder information leaves out its slot, although the slots of
/// other attributes are kept.
// @spec META-CHECK-003, META-CHECK-004
fn locatable<S: Selection>(returned: AttributeSet, read: ReadKind) -> AttributeSet {
    let finder_info = common::finder_info::BIT;
    let slot_is_missing =
        selected::<S>().common & finder_info != 0 && returned.common & finder_info == 0;
    match read {
        ReadKind::Single if slot_is_missing => {
            let kept = const {
                common_bits_before::<common::finder_info>()
                    | ATTR_CMN_RETURNED_ATTRS
                    | ATTR_CMN_ERROR
            };
            AttributeSet {
                common: returned.common & kept,
                ..AttributeSet::EMPTY
            }
        }
        ReadKind::Single | ReadKind::Bulk => returned,
    }
}

/// Returns the position of the end of the last slot, relative to the end of the common section.
fn slots_end<S: Selection>(metadata: Metadata<'_, S>) -> Result<usize, Mismatch> {
    match S::KIND {
        Kind::Volumes => return Ok(const { section_size::<S>(Section::Volume) }),
        Kind::Objects => {}
    }
    let Some(object_type) = metadata.attribute::<common::object_type, ObjectType>() else {
        let AttributeSet {
            common: _,
            volume: _,
            directory,
            file,
            extended,
        } = metadata.buffer.returned.get();
        return if directory | file | extended == 0 {
            Ok(0)
        } else {
            Err(Mismatch)
        };
    };
    let first = if object_type == ObjectType::VDIR {
        size_of::<S::Directory>()
    } else {
        size_of::<S::File>()
    };
    Ok(first + const { section_size::<S>(Section::Extended) })
}
