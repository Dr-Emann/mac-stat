use super::check::DeclarationChecked;
use super::declaration::{AttributeList, Declaration, Kind};
use crate::catalogue::constants::{
    ATTR_CMN_ERROR, ATTR_CMN_OBJTYPE, ATTR_CMN_RETURNED_ATTRS, ATTR_VOL_INFO,
};
use crate::catalogue::rows::{InVolumes, rows};
use crate::catalogue::types::AttributeSet;
use crate::{Attribute, BulkReadable, Section};

/// The size of an entry's length and returned set.
const HEADER_SIZE: usize = size_of::<u32>() + size_of::<AttributeSet>();
const ERROR_SIZE: usize = size_of::<u32>();

/// Returns the attributes a declaration lists.
// @spec META-SOUND-006
pub const fn declared<D: Declaration>() -> AttributeSet {
    <D::Attributes as AttributeList>::SET
}

const fn requested_for(declared: AttributeSet, kind: Kind) -> AttributeSet {
    let mut masks = declared;
    masks.common |= ATTR_CMN_RETURNED_ATTRS;
    match kind {
        Kind::Objects => masks.common |= ATTR_CMN_ERROR | ATTR_CMN_OBJTYPE,
        Kind::Volumes => masks.volume |= ATTR_VOL_INFO,
    }
    masks
}

/// Returns the attributes to request from the kernel in a single read.
///
/// Fails to compile if the declaration is one the library must not use, so that no request can be
/// made for it.
// @spec META-LAYOUT-001, META-LAYOUT-002, META-SOUND-002
pub(crate) const fn requested<D: Declaration>() -> AttributeSet {
    let () = <D as DeclarationChecked>::OK;
    requested_for(declared::<D>(), D::KIND)
}

/// Returns the attributes to request from the kernel in a bulk read.
///
/// Fails to compile where [`requested`] does, and if the declaration cannot be used for bulk reads.
// @spec META-SOUND-008
pub(crate) const fn requested_in_bulk<D: BulkReadable>() -> AttributeSet {
    let () = <D as DeclarationChecked>::OK_IN_BULK;
    requested::<D>()
}

/// Returns the bits of a section that a type of the given kind can request.
const fn allowed_bits(section: Section, kind: Kind) -> u32 {
    let rows = rows(section);
    let mut bits = 0;
    let mut index = 0;
    while index < rows.len() {
        let row = rows[index];
        let allowed = match kind {
            Kind::Volumes => match row.in_volumes {
                InVolumes::Allowed => true,
                InVolumes::Forbidden => false,
            },
            Kind::Objects => match section {
                Section::Common | Section::Directory | Section::File | Section::Extended => true,
                Section::Volume => false,
            },
        };
        if allowed {
            bits |= row.bit;
        }
        index += 1;
    }
    bits
}

/// Returns whether every bit in `declared` is an attribute that a type of the given kind can
/// request.
// @spec META-SOUND-004
pub(crate) const fn can_request(declared: AttributeSet, kind: Kind) -> bool {
    let AttributeSet {
        common,
        volume,
        directory,
        file,
        extended,
    } = declared;
    common & !allowed_bits(Section::Common, kind) == 0
        && volume & !allowed_bits(Section::Volume, kind) == 0
        && directory & !allowed_bits(Section::Directory, kind) == 0
        && file & !allowed_bits(Section::File, kind) == 0
        && extended & !allowed_bits(Section::Extended, kind) == 0
}

/// Returns the total size of a section's requested slots that come before `end`.
const fn size_before(section: Section, requested: AttributeSet, end: Option<u32>) -> usize {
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
pub const fn common_size(declared: AttributeSet, kind: Kind) -> usize {
    let size = size_before(Section::Common, requested_for(declared, kind), None);
    match kind {
        Kind::Objects => ERROR_SIZE + size,
        Kind::Volumes => size,
    }
}

/// Returns the size of the directory section.
pub const fn directory_size(declared: AttributeSet) -> usize {
    size_before(Section::Directory, declared, None)
}

/// Returns the size of the file section.
pub const fn file_size(declared: AttributeSet) -> usize {
    size_before(Section::File, declared, None)
}

/// Returns the largest size of the data that a section's references lead to.
const fn largest_data(section: Section, requested: AttributeSet) -> usize {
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
pub const fn largest_entry(declared: AttributeSet, kind: Kind) -> usize {
    let requested = requested_for(declared, kind);
    let directory = directory_size(declared);
    let file = file_size(declared);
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
