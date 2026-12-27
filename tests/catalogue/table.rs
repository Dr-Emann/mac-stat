use mac_stat::__private::{InVolumes, Section, rows};
use mac_stat::{Attribute, common, directory, extended, file, volume};

// @spec CAT-MARK-001
#[test]
fn markers_report_their_section_even_when_names_repeat() {
    assert_eq!(common::name::SECTION, Section::Common);
    assert_eq!(volume::name::SECTION, Section::Volume);
    assert_eq!(directory::link_count::SECTION, Section::Directory);
    assert_eq!(file::link_count::SECTION, Section::File);
    assert_eq!(extended::clone_id::SECTION, Section::Extended);
}

// @spec CAT-MARK-001, CAT-MARK-002
#[test]
fn importing_a_marker_leaves_its_name_free() {
    use mac_stat::common::name;
    let bit = name::BIT;
    let name = "a variable";
    assert_eq!((bit, name), (1, "a variable"));
}

fn allowed_in_volumes(section: Section) -> Vec<&'static str> {
    rows(section)
        .iter()
        .filter(|row| row.in_volumes == InVolumes::Allowed)
        .map(|row| row.name)
        .collect()
}

// @spec CAT-TABLE-013
#[test]
fn the_lists_say_what_volume_types_may_request() {
    assert_eq!(
        allowed_in_volumes(Section::Common),
        [
            "device_id",
            "file_system_id",
            "object_tag",
            "created_time",
            "modified_time",
            "accessed_time",
            "backed_up_time",
            "owner_id",
            "group_id",
            "access_mask",
            "flags",
            "user_access",
        ]
    );
    for section in [Section::Directory, Section::File, Section::Extended] {
        assert!(allowed_in_volumes(section).is_empty(), "{section:?}");
    }
    let volume = rows(Section::Volume);
    assert_eq!(allowed_in_volumes(Section::Volume).len(), volume.len());
}
