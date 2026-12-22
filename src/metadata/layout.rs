use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use super::declaration::{Declaration, Kind};
use crate::catalogue::constants::{
    ATTR_CMN_ERROR, ATTR_CMN_OBJTYPE, ATTR_CMN_RETURNED_ATTRS, ATTR_VOL_INFO,
};
use crate::catalogue::rows::rows;
use crate::{Attribute, Section};

/// The size of an entry's length and returned set.
const HEADER_SIZE: usize = size_of::<u32>() + size_of::<Masks>();
const ERROR_SIZE: usize = size_of::<u32>();

/// A set of attributes, laid out as the kernel's `attribute_set_t`.
#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
pub struct Masks {
    /// Attributes in the common section.
    pub common: u32,
    /// Attributes in the volume section.
    pub volume: u32,
    /// Attributes in the directory section.
    pub directory: u32,
    /// Attributes in the file section.
    pub file: u32,
    /// Attributes in the extended section.
    pub extended: u32,
}

impl Masks {
    /// The set with no attributes.
    pub const EMPTY: Self = Self {
        common: 0,
        volume: 0,
        directory: 0,
        file: 0,
        extended: 0,
    };

    /// Returns the set with the attribute `A` added.
    pub const fn with<A: Attribute>(mut self) -> Self {
        match A::SECTION {
            Section::Common => self.common |= A::BIT,
            Section::Volume => self.volume |= A::BIT,
            Section::Directory => self.directory |= A::BIT,
            Section::File => self.file |= A::BIT,
            Section::Extended => self.extended |= A::BIT,
        }
        self
    }

    pub(crate) const fn section(self, section: Section) -> u32 {
        match section {
            Section::Common => self.common,
            Section::Volume => self.volume,
            Section::Directory => self.directory,
            Section::File => self.file,
            Section::Extended => self.extended,
        }
    }
}

const fn requested_for(declared: Masks, kind: Kind) -> Masks {
    let mut masks = declared;
    masks.common |= ATTR_CMN_RETURNED_ATTRS;
    match kind {
        Kind::Objects => masks.common |= ATTR_CMN_ERROR | ATTR_CMN_OBJTYPE,
        Kind::Volumes => masks.volume |= ATTR_VOL_INFO,
    }
    masks
}

/// Returns the attributes to request from the kernel for a declaration.
// @spec META-LAYOUT-001, META-LAYOUT-002
pub const fn requested<D: Declaration>() -> Masks {
    requested_for(D::DECLARED, D::KIND)
}

/// Returns the total size of a section's requested slots that come before `end`.
const fn size_before(section: Section, requested: Masks, end: Option<u32>) -> usize {
    let requested = requested.section(section);
    let rows = rows(section);
    let mut size = 0;
    let mut index = 0;
    while index < rows.len() {
        let row = rows[index];
        if let Some(end) = end
            && row.bit == end
        {
            break;
        }
        if requested & row.bit != 0 {
            size += row.size;
        }
        index += 1;
    }
    size
}

/// Returns the size of the common section, including the error code that precedes it for objects.
pub const fn common_size(declared: Masks, kind: Kind) -> usize {
    let size = size_before(Section::Common, requested_for(declared, kind), None);
    match kind {
        Kind::Objects => ERROR_SIZE + size,
        Kind::Volumes => size,
    }
}

/// Returns the largest size of the data that a section's references lead to.
const fn largest_data(section: Section, requested: Masks) -> usize {
    let requested = requested.section(section);
    let rows = rows(section);
    let mut size = 0;
    let mut index = 0;
    while index < rows.len() {
        let row = rows[index];
        if requested & row.bit != 0 {
            size += row.largest_data.next_multiple_of(4);
        }
        index += 1;
    }
    size
}

/// Returns the largest size an entry of a declaration can have.
// @spec META-LAYOUT-005
pub const fn largest_entry(declared: Masks, kind: Kind) -> usize {
    let requested = requested_for(declared, kind);
    let directory = size_before(Section::Directory, requested, None);
    let file = size_before(Section::File, requested, None);
    HEADER_SIZE
        + common_size(declared, kind)
        + if directory > file { directory } else { file }
        + size_before(Section::Extended, requested, None)
        + size_before(Section::Volume, requested, None)
        + largest_data(Section::Common, requested)
        + largest_data(Section::Extended, requested)
        + largest_data(Section::Volume, requested)
}

/// Returns the size of a section other than the common one.
pub(crate) const fn section_size<D: Declaration>(section: Section) -> usize {
    size_before(section, requested::<D>(), None)
}

/// Returns the position of an attribute's slot within its section.
// @spec META-DECL-002, META-LAYOUT-003, META-LAYOUT-004
pub(crate) const fn offset<D: Declaration, A: Attribute>() -> usize {
    let offset = size_before(A::SECTION, requested::<D>(), Some(A::BIT));
    match (A::SECTION, D::KIND) {
        (Section::Common, Kind::Objects) => ERROR_SIZE + offset,
        (Section::Common, Kind::Volumes)
        | (Section::Directory | Section::File | Section::Extended | Section::Volume, _) => offset,
    }
}

/// Returns the bits of the common attributes the kernel packs before `A`.
pub(crate) const fn common_bits_before<A: Attribute>() -> u32 {
    let rows = rows(Section::Common);
    let mut bits = 0;
    let mut index = 0;
    while rows[index].bit != A::BIT {
        bits |= rows[index].bit;
        index += 1;
    }
    bits
}
