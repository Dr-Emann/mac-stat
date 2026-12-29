use std::mem::ManuallyDrop;

use zerocopy::Unalign;

use super::selection::{AttributeList, Kind, Selection, SelectionKind};
use super::slots::{FieldStorage, common, directory, extended, file, volume};
use crate::catalogue::constants::{ATTR_CMN_ERROR, ATTR_CMN_RETURNED_ATTRS, ATTR_VOL_INFO};
use crate::catalogue::rows::{InVolumes, rows};
use crate::catalogue::types::AttributeSet;
use crate::{Attribute, BulkReadable, Section};

/// The type of the field for a record's error code, which is empty for selections that describe
/// volumes.
pub(super) type ErrorField<S> =
    <<<S as Selection>::Kind as SelectionKind>::Error as FieldStorage>::Field<u32>;

/// The largest possible record for a selection.
// @spec META-LAYOUT-005
#[repr(C)]
pub(crate) struct MaxRecordStorage<S: Selection> {
    length: Unalign<u32>,
    returned: Unalign<AttributeSet>,
    error: ErrorField<S>,
    common: common::Slots<S>,
    directory_or_file: DirectoryOrFile<S>,
    extended: extended::Slots<S>,
    volume: volume::Slots<S>,
    common_data: common::LongestData<S>,
    extended_data: extended::LongestData<S>,
    volume_data: volume::LongestData<S>,
}

#[repr(C)]
union DirectoryOrFile<S: Selection> {
    directory: ManuallyDrop<directory::Slots<S>>,
    file: ManuallyDrop<file::Slots<S>>,
}

/// Returns the attributes a selection includes.
// @spec META-SOUND-006
pub(crate) const fn selected<S: Selection>() -> AttributeSet {
    <S::Attributes as AttributeList>::SET
}

/// Returns the attributes to request from the kernel in a single read.
///
/// Fails to compile if the selection is one the library must not use, so that no request can be
/// made for it.
// @spec META-LAYOUT-001, META-LAYOUT-002, META-LAYOUT-007, META-SOUND-002
pub(crate) const fn requested<S: Selection>() -> AttributeSet {
    const { require_valid_selection::<S>() };
    let mut masks = AttributeSet {
        common: common::Slots::<S>::SLOT_MASK | ATTR_CMN_RETURNED_ATTRS,
        volume: volume::Slots::<S>::SLOT_MASK,
        directory: directory::Slots::<S>::SLOT_MASK,
        file: file::Slots::<S>::SLOT_MASK,
        extended: extended::Slots::<S>::SLOT_MASK,
    };
    match S::Kind::KIND {
        Kind::Objects => masks.common |= ATTR_CMN_ERROR,
        Kind::Volumes => masks.volume |= ATTR_VOL_INFO,
    }
    masks
}

/// Returns the attributes to request from the kernel in a bulk read.
///
/// Fails to compile where [`requested`] does, and if the selection cannot be used for bulk reads.
// @spec META-SOUND-008
pub(crate) const fn requested_in_bulk<S: BulkReadable>() -> AttributeSet {
    // A hand-written Selects implementation can claim a name missing from the list.
    const {
        assert!(
            selected::<S>().contains::<crate::common::name>(),
            "a selection for bulk reads must include `name`",
        );
    }
    requested::<S>()
}

/// Returns the bits of a section that a selection of the given kind can request.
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

// @spec META-SOUND-004, CAT-SAFE-001
pub(super) const fn require_valid_selection<S: Selection>() {
    let kind = S::Kind::KIND;
    let AttributeSet {
        common,
        volume,
        directory,
        file,
        extended,
    } = selected::<S>();
    assert!(
        common & !allowed_bits(Section::Common, kind) == 0
            && volume & !allowed_bits(Section::Volume, kind) == 0
            && directory & !allowed_bits(Section::Directory, kind) == 0
            && file & !allowed_bits(Section::File, kind) == 0
            && extended & !allowed_bits(Section::Extended, kind) == 0,
        "the selection requests an attribute that this kind of selection cannot have",
    );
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
