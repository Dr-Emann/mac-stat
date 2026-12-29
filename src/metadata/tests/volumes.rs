//! Reads mounted volumes.

use std::ffi::{CStr, CString};
use std::mem::MaybeUninit;
use std::path::Path;

use super::kernel::single;
use crate::selection;

selection! {
    struct Volume {
        volume {
            owner, file_system_type_name, uuid, mounted_device, mount_flags, name, mount_point,
            size, file_system_type,
        }
        common { device_id, file_system_id }
    }
}

selection! { struct VolumeName { volume { name } } }

// @spec META-CHECK-005
#[test]
fn a_volume_record_must_include_its_last_slot() {
    selection! { struct Size { volume { size } } }
    let mut record = single::<Size>(Path::new("/"));
    let length = size_of::<crate::metadata::layout::MaxRecordStorage<Size>>() - 1;
    record.bytes.truncate(length);
    record.set_word(0, length as u32);
    assert!(record.check::<Size>().is_err());
}

fn statfs(path: &str) -> libc::statfs {
    let path = CString::new(path).unwrap();
    let mut stat = MaybeUninit::uninit();
    assert_eq!(unsafe { libc::statfs(path.as_ptr(), stat.as_mut_ptr()) }, 0);
    unsafe { stat.assume_init() }
}

// @spec META-LAYOUT-002, META-VIEW-003, META-GET-011, META-GET-012
#[test]
fn values_match_statfs() {
    for path in ["/", "/dev", "/System/Volumes/Data"] {
        let stat = statfs(path);
        let mut record = single::<Volume>(Path::new(path));
        let entry = record.check::<Volume>().unwrap();
        let volume = entry.volume();
        let string = |chars: &[libc::c_char]| unsafe { CStr::from_ptr(chars.as_ptr()) }.to_owned();
        assert_eq!(volume.file_system_type(), Some(stat.f_type));
        assert_eq!(
            volume.size(),
            Some((stat.f_blocks * u64::from(stat.f_bsize)) as i64)
        );
        assert_eq!(
            volume.mount_point(),
            Some(string(&stat.f_mntonname).as_c_str())
        );
        assert_eq!(
            volume.mounted_device(),
            Some(string(&stat.f_mntfromname).as_c_str())
        );
        assert_eq!(
            volume.file_system_type_name(),
            Some(string(&stat.f_fstypename).as_c_str())
        );
        assert_eq!(
            volume.mount_point_bytes(),
            Some(string(&stat.f_mntonname).as_bytes_with_nul())
        );
        assert_eq!(
            volume.mounted_device_bytes(),
            Some(string(&stat.f_mntfromname).as_bytes_with_nul())
        );
        assert_eq!(
            volume.file_system_type_name_bytes(),
            Some(string(&stat.f_fstypename).as_bytes_with_nul())
        );
        assert_eq!(
            volume.name_bytes(),
            volume.name().map(CStr::to_bytes_with_nul)
        );
        assert_eq!(volume.owner(), Some(stat.f_owner));
        assert_eq!(
            entry.file_system_id().unwrap().parts[0],
            entry.device_id().unwrap()
        );
    }
}

// @spec META-GET-001, META-GET-012
#[test]
fn a_volume_without_a_name_can_be_read() {
    let mut record = single::<VolumeName>(Path::new("/dev"));
    let volume = record.check::<VolumeName>().unwrap().volume();
    assert_eq!((volume.name(), volume.name_bytes()), (None, None));
}
