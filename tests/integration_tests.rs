use mac_stat::{attr, get_metadata, AttributeSet};
use std::fs::{self, File};
use std::io::Write;
use std::mem::MaybeUninit;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::{tempdir, TempDir};

#[test]
fn test_file_basic_metadata() {
    let temp_dir = setup_temp_dir();
    let test_content = "Hello, world! This is test content for file size verification.";
    let test_file = create_test_file(&temp_dir, "test_file.txt", test_content);

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::NAME | attr::file::TOTAL_SIZE | attr::cmn::OBJECT_TYPE;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check file name
    let name = metadata.name().expect("Name should be available");
    assert_eq!(name.to_str().unwrap(), "test_file.txt");

    // Check file size matches our test content
    let size = metadata
        .total_size()
        .expect("Total size should be available");
    assert_eq!(size, test_content.len() as u64);

    // Check object type is a regular file
    let obj_type = metadata
        .object_type()
        .expect("Object type should be available");
    assert_eq!(obj_type, mac_stat::FileObjectType::REGULAR);
}

#[test]
fn test_directory_metadata() {
    let temp_dir = setup_temp_dir();
    let test_dir = temp_dir.path().join("test_directory");
    fs::create_dir(&test_dir).expect("Failed to create test directory");

    // Create a few files in the directory
    create_test_file(&temp_dir, "test_directory/file1.txt", "content1");
    create_test_file(&temp_dir, "test_directory/file2.txt", "content2");
    create_test_file(&temp_dir, "test_directory/file3.txt", "content3");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::NAME | attr::dir::ENTRY_COUNT | attr::cmn::OBJECT_TYPE;

    let metadata = get_metadata(&mut buffer, &test_dir, attrs).expect("Failed to get metadata");

    // Check directory name
    let name = metadata.name().expect("Name should be available");
    assert_eq!(name.to_str().unwrap(), "test_directory");

    // Check object type is a directory
    let obj_type = metadata
        .object_type()
        .expect("Object type should be available");
    assert_eq!(obj_type, mac_stat::FileObjectType::DIRECTORY);

    // Check entry count includes our files (note: may not include . and .. on all filesystems)
    let entry_count = metadata
        .dir_entry_count()
        .expect("Entry count should be available");
    // Should have at least our 3 files
    assert!(
        entry_count >= 3,
        "Expected at least 3 entries, got {}",
        entry_count
    );
}

#[test]
fn test_time_attributes_are_recent() {
    let temp_dir = setup_temp_dir();
    let before_creation = SystemTime::now();
    let test_file = create_test_file(&temp_dir, "time_test.txt", "time test content");
    let after_creation = SystemTime::now();

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = AttributeSet::TIMES; // Includes all time attributes

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check creation time
    if let Some(creation_time) = metadata.creation_time() {
        let creation_system_time = SystemTime::from(creation_time);
        assert!(
            creation_system_time >= before_creation && creation_system_time <= after_creation,
            "Creation time should be between {} and {}, but was {}",
            before_creation
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            after_creation.duration_since(UNIX_EPOCH).unwrap().as_secs(),
            creation_system_time
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs()
        );
    }

    // Check modification time
    if let Some(mod_time) = metadata.modification_time() {
        let mod_system_time = SystemTime::from(mod_time);
        assert!(
            mod_system_time >= before_creation && mod_system_time <= after_creation,
            "Modification time should be recent"
        );
    }

    // Check access time (should be very recent)
    if let Some(access_time) = metadata.access_time() {
        let access_system_time = SystemTime::from(access_time);
        let now = SystemTime::now();
        let time_diff = now
            .duration_since(access_system_time)
            .unwrap_or(Duration::from_secs(0));
        assert!(
            time_diff < Duration::from_secs(10),
            "Access time should be within 10 seconds of now"
        );
    }
}

#[test]
fn test_ownership_and_permissions() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "perms_test.txt", "permissions test");

    // Set specific permissions
    let perms = fs::Permissions::from_mode(0o644);
    fs::set_permissions(&test_file, perms).expect("Failed to set permissions");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = AttributeSet::OWNERSHIP; // Includes owner_id, group_id, permissions

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check permissions
    if let Some(permissions) = metadata.permissions() {
        // Should match what we set (0o644)
        assert_eq!(permissions & 0o777, 0o644);
    }

    // Check owner ID (should be current user)
    if let Some(owner_id) = metadata.owner_id() {
        let current_uid = unsafe { libc::getuid() };
        assert_eq!(owner_id, current_uid);
    }

    // Check group ID
    if let Some(group_id) = metadata.group_id() {
        // Just verify it's a valid group ID (non-zero for most cases)
        assert!(group_id > 0, "Group ID should be valid");
    }
}

#[test]
fn test_mixed_attributes_file_and_directory() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "mixed_test.txt", "mixed attributes test");
    let test_dir = temp_dir.path().join("mixed_test_dir");
    fs::create_dir(&test_dir).expect("Failed to create test directory");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    // Mix file-specific, directory-specific, and common attributes
    let attrs =
        attr::cmn::NAME | attr::file::TOTAL_SIZE | attr::dir::ENTRY_COUNT | attr::cmn::OBJECT_TYPE;

    // Test on file - should get name, total_size, and object_type (but not entry_count)
    let file_metadata =
        get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get file metadata");
    assert!(file_metadata.name().is_some());
    assert!(file_metadata.total_size().is_some());
    assert!(file_metadata.object_type().is_some());
    assert!(file_metadata.dir_entry_count().is_none()); // Should be None for files

    // Test on directory - should get name, entry_count, and object_type (but not total_size)
    let mut buffer2 = [MaybeUninit::<u8>::uninit(); 4096];
    let dir_metadata =
        get_metadata(&mut buffer2, &test_dir, attrs).expect("Failed to get directory metadata");
    assert!(dir_metadata.name().is_some());
    assert!(dir_metadata.dir_entry_count().is_some());
    assert!(dir_metadata.object_type().is_some());
    assert!(dir_metadata.total_size().is_none()); // Should be None for directories
}

#[test]
fn test_large_file_size() {
    let temp_dir = setup_temp_dir();
    let large_content = "x".repeat(65536); // 64KB
    let test_file = create_test_file(&temp_dir, "large_file.txt", &large_content);

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::file::TOTAL_SIZE | attr::file::DATA_LENGTH;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check file size matches our large content
    let total_size = metadata
        .total_size()
        .expect("Total size should be available");
    assert_eq!(total_size, 65536);

    // Data length should be the same for regular files
    if let Some(data_length) = metadata.data_length() {
        assert_eq!(data_length, 65536);
    }
}

#[test]
fn test_device_and_filesystem_ids() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "ids_test.txt", "device and fs id test");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::DEVICE_ID | attr::cmn::FILESYSTEM_ID;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check device ID is present and valid
    if let Some(device_id) = metadata.device_id() {
        assert!(device_id > 0, "Device ID should be valid");
    }

    // Check filesystem ID is present and valid
    if let Some(fs_id) = metadata.filesystem_id() {
        assert!(fs_id != 0, "Filesystem ID should be valid");
    }
}

#[test]
fn test_empty_file() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "empty.txt", "");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::NAME | attr::file::TOTAL_SIZE;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    let size = metadata
        .total_size()
        .expect("Total size should be available");
    assert_eq!(size, 0);

    let name = metadata.name().expect("Name should be available");
    assert_eq!(name.to_str().unwrap(), "empty.txt");
}

#[test]
fn test_insufficient_buffer_size() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "buffer_test.txt", "buffer size test");

    // Use a very small buffer that should be insufficient
    let mut tiny_buffer = [MaybeUninit::<u8>::uninit(); 16];
    let attrs = AttributeSet::BASIC | AttributeSet::TIMES | AttributeSet::OWNERSHIP;

    let result = get_metadata(&mut tiny_buffer, &test_file, attrs);

    // Should fail when buffer is too small
    assert!(result.is_err());
    if let Err(error) = result {
        // Could be OutOfMemory or InvalidData depending on buffer size and alignment
        assert!(matches!(
            error.kind(),
            std::io::ErrorKind::OutOfMemory
                | std::io::ErrorKind::InvalidData
                | std::io::ErrorKind::InvalidInput
        ));
    }
}

// Helper functions

fn setup_temp_dir() -> TempDir {
    tempdir().expect("Failed to create temporary directory")
}

fn create_test_file(temp_dir: &TempDir, relative_path: &str, content: &str) -> std::path::PathBuf {
    let file_path = temp_dir.path().join(relative_path);

    // Create parent directories if needed
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent).expect("Failed to create parent directories");
    }

    let mut file = File::create(&file_path).expect("Failed to create test file");
    file.write_all(content.as_bytes())
        .expect("Failed to write test content");
    file.sync_all().expect("Failed to sync file");

    file_path
}
