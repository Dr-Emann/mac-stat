//! Reads real files, directories, and devices.

use std::ffi::{CStr, CString};
use std::fmt::Debug;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::path::Path;

use super::kernel::{bulk, directory, single};
use crate::types::ObjectType;
use crate::views::{Directory, Extended, File, Volume};
use crate::{DescribesObjects, Metadata, Selection, Selects, file, selection};

selection! {
    struct Entry {
        extended { no_firmlink_path, link_id, relative_path }
        file { data_length, link_count }
        common {
            full_path, file_id, access_mask, group_id, owner_id, modified_time, object_type,
            device_id, name,
        }
        directory { entry_count }
    }
}

// @spec META-DECL-001, META-DECL-002, META-LAYOUT-001, META-GET-001, META-VIEW-001, META-VIEW-002
// @spec META-VIEW-003, META-GET-011, META-GET-012
#[test]
fn values_match_stat() {
    let root = directory("stat");
    let cases = [
        (root.join("file.txt"), ObjectType::VREG),
        (root.join("inner"), ObjectType::VDIR),
        ("/dev/null".into(), ObjectType::VCHR),
        ("/dev".into(), ObjectType::VDIR),
    ];
    for (path, object_type) in cases {
        let stat = fs::metadata(&path).unwrap();
        let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
        let mut entry = single::<Entry>(&path);
        let entry = entry.check::<Entry>().unwrap();

        let name = CString::new(path.file_name().unwrap().as_bytes()).unwrap();
        assert_eq!(entry.name(), Some(name.as_c_str()));
        assert_eq!(entry.full_path(), Some(c_path.as_c_str()));
        assert_eq!(entry.name_bytes(), Some(name.as_bytes_with_nul()));
        assert_eq!(entry.full_path_bytes(), Some(c_path.as_bytes_with_nul()));
        assert_eq!(entry.object_type(), Some(object_type));
        assert_eq!(entry.device_id(), Some(stat.dev() as i32));
        assert_eq!(entry.file_id(), Some(stat.ino()));
        assert_eq!(entry.owner_id(), Some(stat.uid()));
        assert_eq!(entry.group_id(), Some(stat.gid()));
        assert_eq!(entry.access_mask().unwrap().bits(), stat.mode());
        assert_eq!(entry.modified_time().unwrap().seconds, stat.mtime());
        let extended = entry.extended();
        assert!(extended.no_firmlink_path().is_some());
        assert_eq!(
            extended.no_firmlink_path_bytes(),
            extended.no_firmlink_path().map(CStr::to_bytes_with_nul)
        );
        assert!(extended.relative_path().is_some());
        assert_eq!(
            extended.relative_path_bytes(),
            extended.relative_path().map(CStr::to_bytes_with_nul)
        );

        assert_eq!(entry.directory().is_some(), stat.is_dir());
        assert_eq!(entry.file().is_some(), !stat.is_dir());
        if let Some(file) = entry.file() {
            assert_eq!(file.data_length(), Some(stat.len() as i64));
            assert_eq!(file.link_count(), Some(stat.nlink() as u32));
        }
    }
    let mut inner = single::<Entry>(&root.join("inner"));
    let inner = inner.check::<Entry>().unwrap().directory().unwrap();
    assert_eq!(inner.entry_count(), Some(2));
}

/// Selects every listed attribute together, and checks that each has the same value there as
/// in a selection that has it alone.
macro_rules! same_alone_and_together {
    ($($section:ident { $($name:ident)* })*) => {
        fn mismatches(path: &Path) -> Vec<&'static str> {
            selection! { struct Together { $($section { $($name),* })* } }
            let mut together = single::<Together>(path);
            let together = together.check::<Together>().unwrap();
            let mut mismatches = Vec::new();
            $($({
                selection! { struct Alone { $section { $name } } }
                let mut alone = single::<Alone>(path);
                let alone = alone.check::<Alone>().unwrap();
                if value!(alone $section $name) != value!(together $section $name) {
                    mismatches.push(concat!(stringify!($section), "::", stringify!($name)));
                }
            })*)*
            mismatches
        }
    };
}

macro_rules! value {
    ($entry:ident common $name:ident) => {
        format!("{:?}", $entry.$name())
    };
    ($entry:ident extended $name:ident) => {
        format!("{:?}", $entry.extended().$name())
    };
    ($entry:ident $section:ident $name:ident) => {
        format!("{:?}", $entry.$section().map(|view| view.$name()))
    };
}

same_alone_and_together! {
    common {
        name device_id file_system_id object_type object_tag created_time modified_time
        changed_time accessed_time backed_up_time finder_info owner_id group_id access_mask flags
        generation_count document_id user_access access_control_list owner_uuid group_uuid file_id
        parent_id full_path added_time data_protection_class
    }
    directory { link_count entry_count mount_status allocated_size io_block_size data_length }
    file {
        link_count total_size allocated_size io_block_size device_type data_length
        data_allocated_size
    }
    extended {
        relative_path private_size link_id no_firmlink_path real_device_id real_file_system_id
        clone_id extended_flags recursive_generation_count attribution_tag clone_reference_count
    }
}

// @spec META-LAYOUT-003
#[test]
fn an_attribute_has_the_same_value_whatever_else_is_selected() {
    let root = directory("together");
    let none: Vec<&str> = Vec::new();
    for path in [
        &root.join("file.txt"),
        &root,
        Path::new("/"),
        Path::new("/System/Volumes/Data"),
    ] {
        assert_eq!(mismatches(path), none, "{}", path.display());
    }
}

selection! {
    struct Listed {
        common { name, object_type, file_id, modified_time, finder_info, access_control_list }
        directory { entry_count }
        file { data_length }
        extended { clone_id }
    }
}

// @spec META-LAYOUT-004
#[test]
fn bulk_and_single_reads_agree() {
    let root = directory("bulk");
    let mut entries = bulk::<Listed>(&root);
    assert_eq!(entries.len(), 2);
    for entry in &mut entries {
        let entry = entry.check::<Listed>().unwrap();
        let name = entry.name().unwrap().to_str().unwrap();
        let mut alone = single::<Listed>(&root.join(name));
        let alone = alone.check::<Listed>().unwrap();
        assert_eq!(format!("{entry:?}"), format!("{alone:?}"));
    }
}

selection! {
    struct Shown {
        file { data_length, link_count }
        directory { entry_count }
        common { file_system_id, name }
    }
}

// @spec META-DEBUG-001, META-DEBUG-002, META-DEBUG-003, META-DEBUG-004
#[test]
fn debug_shows_what_is_selected() {
    let root = directory("debug");
    let mut entry = single::<Shown>(&root.join("file.txt"));
    let entry = entry.check::<Shown>().unwrap();
    let id = entry.file_system_id();
    assert_eq!(
        format!("{entry:?}"),
        format!(
            "Shown {{ name: Some(\"file.txt\"), file_system_id: {id:?}, directory: None, \
             file: Some(File {{ link_count: Some(1), data_length: Some(5) }}) }}"
        )
    );
}

selection! { struct NameOnly { common { name } } }

fn length<S: DescribesObjects + Selects<file::data_length>>(entry: Metadata<'_, S>) -> Option<i64> {
    let copy = entry;
    entry.file().and(copy.file()).and_then(File::data_length)
}

// @spec META-DECL-011, META-GET-004, META-GET-006, META-VIEW-004, META-VIEW-006
#[test]
fn metadata_and_views_are_copies_that_borrow_the_buffer() {
    let path = directory("borrow").join("file.txt");
    let mut entry = single::<NameOnly>(&path);
    let name: &CStr = {
        let entry = entry.check::<NameOnly>().unwrap();
        assert!(entry.file().is_some() && entry.directory().is_none());
        entry.name().unwrap()
    };
    assert_eq!(name, c"file.txt");
    assert_eq!(
        length(single::<Listed>(&path).check::<Listed>().unwrap()),
        Some(5)
    );
}

// @spec META-GET-015
#[test]
fn metadata_and_views_of_any_selection_can_be_shared_between_threads() {
    fn requires<T: Send + Sync + UnwindSafe + RefUnwindSafe>() {}
    fn for_any_selection<'a, S: Selection + 'a>() {
        requires::<Metadata<'a, S>>();
        requires::<Directory<'a, S>>();
        requires::<File<'a, S>>();
        requires::<Extended<'a, S>>();
        requires::<Volume<'a, S>>();
    }
    for_any_selection::<NameOnly>();
}

selection! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Derived {
        common { name }
    }
}

// @spec META-DECL-003
#[test]
fn derives_apply_to_the_generated_type() {
    fn requires<T: Debug + Copy + PartialEq>() {}
    requires::<Derived>();
}
