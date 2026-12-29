use std::error::Error;
use std::{fmt, io};

use zerocopy::FromBytes;

use super::layout::require_valid_selection;
use super::selection::{Kind, Selection, SelectionKind};
use super::slots::{directory, extended, file, volume};
use super::{Metadata, Record};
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

/// Checks the bytes of a record returned for a request for `S`'s attributes.
// @spec META-CHECK-001, META-CHECK-002, META-CHECK-004
// @spec META-CHECK-005, META-CHECK-006, META-CHECK-010, META-SOUND-002
pub(crate) fn check<S: Selection>(bytes: &[u8]) -> Result<Metadata<'_, S>, LayoutMismatch> {
    const { require_valid_selection::<S>() };
    let Ok(record) = Record::<S>::ref_from_bytes(bytes) else {
        return Err(LayoutMismatch);
    };
    if usize::try_from(record.length.get()) != Ok(bytes.len()) {
        return Err(LayoutMismatch);
    }
    let returned = record.reported_attributes.get();
    if S::Kind::KIND == Kind::Objects
        && !returned.contains::<common::object_type>()
        && returned.directory | returned.file | returned.extended != 0
    {
        return Err(LayoutMismatch);
    }
    let slots_end = record.slots_end();
    if record.tail_after_common.len() < slots_end {
        return Err(LayoutMismatch);
    }
    Ok(Metadata { record, slots_end })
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
