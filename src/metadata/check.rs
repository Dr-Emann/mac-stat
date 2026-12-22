use std::error::Error;
use std::{fmt, io};

use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unalign};

use super::declaration::{Declaration, Kind};
use super::layout::{Masks, common_bits_before, section_size};
use super::{Buffer, Metadata};
use crate::catalogue::constants::{ATTR_CMN_ERROR, ATTR_CMN_RETURNED_ATTRS};
use crate::types::ObjectType;
use crate::{Attribute, Section, common};

/// The kind of call an entry came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadKind {
    /// A read of one object or volume.
    Single,
    /// A read of a directory's entries.
    Bulk,
}

/// The error for an entry that does not have the layout its type expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mismatch;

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
    returned: Unalign<Masks>,
}

/// Checks the bytes of an entry returned for a request for `D`'s attributes.
///
/// Attributes whose position is unknown are removed from the entry's returned set.
// @spec META-CHECK-001, META-CHECK-002, META-CHECK-005, META-CHECK-006
pub fn check<D: Declaration>(
    bytes: &mut [u8],
    read: ReadKind,
) -> Result<Metadata<'_, D>, Mismatch> {
    let length = bytes.len();
    let Ok((header, _)) = Header::mut_from_prefix(bytes) else {
        return Err(Mismatch);
    };
    if usize::try_from(header.length.get()) != Ok(length) {
        return Err(Mismatch);
    }
    header
        .returned
        .set(locatable::<D>(header.returned.get(), read));

    let Ok(buffer) = Buffer::<D>::ref_from_bytes(bytes) else {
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
fn locatable<D: Declaration>(returned: Masks, read: ReadKind) -> Masks {
    let finder_info = common::finder_info::BIT;
    let slot_is_missing =
        D::DECLARED.common & finder_info != 0 && returned.common & finder_info == 0;
    match read {
        ReadKind::Single if slot_is_missing => {
            let kept = const {
                common_bits_before::<common::finder_info>()
                    | ATTR_CMN_RETURNED_ATTRS
                    | ATTR_CMN_ERROR
            };
            Masks {
                common: returned.common & kept,
                ..Masks::EMPTY
            }
        }
        ReadKind::Single | ReadKind::Bulk => returned,
    }
}

/// Returns the position of the end of the last slot, relative to the end of the common section.
fn slots_end<D: Declaration>(metadata: Metadata<'_, D>) -> Result<usize, Mismatch> {
    match D::KIND {
        Kind::Volumes => return Ok(const { section_size::<D>(Section::Volume) }),
        Kind::Objects => {}
    }
    let Some(object_type) = metadata.attribute::<common::object_type>() else {
        let Masks {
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
        const { section_size::<D>(Section::Directory) }
    } else {
        const { section_size::<D>(Section::File) }
    };
    Ok(first + const { section_size::<D>(Section::Extended) })
}
