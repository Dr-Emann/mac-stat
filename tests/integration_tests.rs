use mac_stat::{AttributeSet, attr, get_children_metadata, get_metadata, sys};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write;
use std::mem::MaybeUninit;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::{TempDir, tempdir};

#[test]
fn test_file_basic_metadata() {
    let temp_dir = setup_temp_dir();
    let test_content = "Hello, world! This is test content for file size verification.";
    let test_file = create_test_file(&temp_dir, "test_file.txt", test_content);

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::NAME | attr::file::TOTALSIZE | attr::cmn::OBJTYPE;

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
        .obj_type()
        .expect("Object type should be available");
    assert_eq!(obj_type, sys::FileObjectType::REGULAR);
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
    let attrs = attr::cmn::NAME | attr::dir::ENTRYCOUNT | attr::cmn::OBJTYPE;

    let metadata = get_metadata(&mut buffer, &test_dir, attrs).expect("Failed to get metadata");

    // Check directory name
    let name = metadata.name().expect("Name should be available");
    assert_eq!(name.to_str().unwrap(), "test_directory");

    // Check object type is a directory
    let obj_type = metadata
        .obj_type()
        .expect("Object type should be available");
    assert_eq!(obj_type, sys::FileObjectType::DIRECTORY);

    // Check entry count includes our files
    let entry_count = metadata
        .entry_count()
        .expect("Entry count should be available");
    // Should have our 3 files
    assert_eq!(entry_count, 3, "Expected 3 entries, got {}", entry_count);
}

#[test]
fn test_time_attributes_are_recent() {
    let temp_dir = setup_temp_dir();
    let before_creation = SystemTime::now();
    let test_file = create_test_file(&temp_dir, "time_test.txt", "time test content");
    let after_creation = SystemTime::now();

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = AttributeSet::from(attr::cmn::CRTIME);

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
    let attrs = attr::cmn::OWNERID | attr::cmn::GRPID | attr::cmn::ACCESSMASK;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check permissions
    if let Some(permissions) = metadata.access_mask() {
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
        attr::cmn::NAME | attr::file::TOTALSIZE | attr::dir::ENTRYCOUNT | attr::cmn::OBJTYPE;

    // Test on file - should get name, total_size, and object_type (but not entry_count)
    let file_metadata =
        get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get file metadata");
    assert!(file_metadata.name().is_some());
    assert!(file_metadata.total_size().is_some());
    assert!(file_metadata.obj_type().is_some());
    assert!(file_metadata.entry_count().is_none()); // Should be None for files

    // Test on directory - should get name, entry_count, and object_type (but not total_size)
    let mut buffer2 = [MaybeUninit::<u8>::uninit(); 4096];
    let dir_metadata =
        get_metadata(&mut buffer2, &test_dir, attrs).expect("Failed to get directory metadata");
    assert!(dir_metadata.name().is_some());
    assert!(dir_metadata.entry_count().is_some());
    assert!(dir_metadata.obj_type().is_some());
    assert!(dir_metadata.total_size().is_none()); // Should be None for directories
}

#[test]
fn test_large_file_size() {
    let temp_dir = setup_temp_dir();
    let large_content = "x".repeat(65536); // 64KB
    let test_file = create_test_file(&temp_dir, "large_file.txt", &large_content);

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::file::TOTALSIZE | attr::file::DATALENGTH;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check file size matches our large content
    let total_size = metadata
        .total_size()
        .expect("Total size should be available");
    assert_eq!(total_size, 65536);

    // Data length should be the same for regular files
    if let Some(data_length) = metadata.file_data_length() {
        assert_eq!(data_length, 65536);
    }
}

#[test]
fn test_device_and_filesystem_ids() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "ids_test.txt", "device and fs id test");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::DEVID | attr::cmn::FSID;

    let metadata = get_metadata(&mut buffer, &test_file, attrs).expect("Failed to get metadata");

    // Check device ID is present and valid
    if let Some(device_id) = metadata.dev_id() {
        assert!(device_id > 0, "Device ID should be valid");
    }

    // Check filesystem ID is present and valid
    if let Some(fs_id) = metadata.fs_id() {
        assert_ne!(fs_id, [0; 2], "Filesystem ID should be valid");
    }
}

#[test]
fn test_empty_file() {
    let temp_dir = setup_temp_dir();
    let test_file = create_test_file(&temp_dir, "empty.txt", "");

    let mut buffer = [MaybeUninit::<u8>::uninit(); 4096];
    let attrs = attr::cmn::NAME | attr::file::TOTALSIZE;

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
    let attrs = AttributeSet::ALL;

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

// Bulk iteration tests

#[test]
fn test_bulk_basic_iteration() {
    let temp_dir = setup_temp_dir();

    // Create several test files
    create_test_file(&temp_dir, "file1.txt", "content 1");
    create_test_file(&temp_dir, "file2.txt", "content 2");
    create_test_file(&temp_dir, "file3.txt", "content 3");

    // Open directory
    let dir = File::open(temp_dir.path()).expect("Failed to open directory");
    let attrs = attr::cmn::NAME | attr::cmn::OBJTYPE;

    let mut iter = get_children_metadata(&dir, attrs).expect("Failed to create iterator");
    let mut buffer = vec![MaybeUninit::uninit(); 64 * 1024];

    let mut entry_names = Vec::new();

    // Iterate over all entries
    while let Some(chunk) = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk")
    {
        for result in chunk {
            let metadata = result.expect("Failed to parse entry");
            let name = metadata.name().unwrap();
            entry_names.push(name.to_str().unwrap().to_string());
        }
    }

    entry_names.sort_unstable();
    insta::assert_debug_snapshot!(entry_names, @r#"
    [
        "file1.txt",
        "file2.txt",
        "file3.txt",
    ]
    "#);
}

#[test]
fn test_bulk_empty_directory() {
    let temp_dir = setup_temp_dir();

    let dir = File::open(&temp_dir).expect("Failed to open directory");
    let attrs = AttributeSet::from(attr::cmn::NAME);

    let mut iter = get_children_metadata(&dir, attrs).expect("Failed to create iterator");
    let mut buffer = [MaybeUninit::uninit(); 4096];

    let chunk = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk");
    assert!(chunk.is_none(), "should have no chunks: {chunk:?}");
}

#[test]
fn test_bulk_with_file_attributes() {
    let temp_dir = setup_temp_dir();

    // Create files with different sizes
    create_test_file(&temp_dir, "small.txt", "x");
    create_test_file(&temp_dir, "medium.txt", &"y".repeat(1000));
    create_test_file(&temp_dir, "large.txt", &"z".repeat(10000));

    let dir = File::open(temp_dir.path()).expect("Failed to open directory");
    let attrs = attr::cmn::NAME | attr::file::TOTALSIZE | attr::cmn::OBJTYPE;

    let mut iter = get_children_metadata(&dir, attrs).expect("Failed to create iterator");
    let mut buffer = vec![MaybeUninit::uninit(); 64 * 1024];

    let mut files = BTreeMap::new();

    while let Some(chunk) = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk")
    {
        for result in chunk {
            let metadata = result.expect("Failed to parse entry");
            let name = metadata.name().unwrap();
            let name_str = name.to_str().unwrap();
            let size = metadata.total_size().unwrap();
            files.insert(name_str.to_string(), size);
        }
    }

    insta::assert_debug_snapshot!(files, @r#"
    {
        "large.txt": 10000,
        "medium.txt": 1000,
        "small.txt": 1,
    }
    "#);
}

#[test]
fn test_bulk_small_buffer() {
    let temp_dir = setup_temp_dir();

    const COUNT: usize = 200;
    // Create many files to test buffer overflow handling
    for i in 0..COUNT {
        create_test_file(&temp_dir, &format!("file{}.txt", i), "content");
    }

    let dir = File::open(temp_dir.path()).expect("Failed to open directory");
    let attrs = AttributeSet::from(attr::cmn::NAME);

    let mut iter = get_children_metadata(&dir, attrs).expect("Failed to create iterator");
    // Use a small buffer to force multiple chunks
    let mut buffer = vec![MaybeUninit::uninit(); 512];

    let mut total_count = 0;
    let mut chunk_count = 0;

    while let Some(chunk) = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk")
    {
        chunk_count += 1;
        for result in chunk {
            result.expect("Failed to parse entry");
            total_count += 1;
        }
    }

    // Should have found all our files (getattrlistbulk does NOT include . and ..)
    assert_eq!(total_count, COUNT);
    // Should have required multiple chunks with small buffer
    assert!(
        chunk_count > 1,
        "Expected multiple chunks with small buffer, got {}",
        chunk_count
    );
}

#[test]
fn test_bulk_mixed_file_types() {
    let temp_dir = setup_temp_dir();

    // Create different types of entries
    create_test_file(&temp_dir, "regular.txt", "regular file");
    fs::create_dir(temp_dir.path().join("subdir")).expect("Failed to create subdirectory");

    let dir = File::open(temp_dir.path()).expect("Failed to open directory");
    let attrs =
        attr::cmn::NAME | attr::cmn::OBJTYPE | attr::file::TOTALSIZE | attr::dir::ENTRYCOUNT;

    let mut iter = get_children_metadata(&dir, attrs).expect("Failed to create iterator");
    let mut buffer = vec![MaybeUninit::uninit(); 64 * 1024];

    let mut found_file = false;
    let mut found_dir = false;

    while let Some(chunk) = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk")
    {
        for result in chunk {
            let metadata = result.expect("Failed to parse entry");
            if let Some(name) = metadata.name() {
                let name_str = name.to_str().unwrap();
                let obj_type = metadata.obj_type().unwrap();
                match name_str {
                    "regular.txt" => {
                        assert_eq!(obj_type, sys::FileObjectType::REGULAR);
                        assert!(metadata.total_size().unwrap() > 0);
                        assert!(metadata.entry_count().is_none());
                        found_file = true;
                    }
                    "subdir" => {
                        assert_eq!(obj_type, sys::FileObjectType::DIRECTORY);
                        assert_eq!(metadata.entry_count().unwrap(), 0);
                        assert!(metadata.total_size().is_none());
                        found_dir = true;
                    }
                    _ => panic!("Only regular.txt and subdir are expected"),
                }
            }
        }
    }

    assert!(found_file, "Should have found regular file");
    assert!(found_dir, "Should have found subdirectory");
}

#[test]
fn test_bulk_rewind() {
    let temp_dir = setup_temp_dir();

    // Create several test files
    create_test_file(&temp_dir, "file1.txt", "content 1");
    create_test_file(&temp_dir, "file2.txt", "content 2");
    create_test_file(&temp_dir, "file3.txt", "content 3");

    let dir = File::open(temp_dir.path()).expect("Failed to open directory");
    let attrs = attr::cmn::NAME | attr::cmn::OBJTYPE;

    let mut iter = get_children_metadata(&dir, attrs).expect("Failed to create iterator");
    let mut buffer = vec![MaybeUninit::uninit(); 64 * 1024];

    // First pass - collect all entries
    let mut first_pass = Vec::new();
    while let Some(chunk) = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk")
    {
        for result in chunk {
            let metadata = result.expect("Failed to parse entry");
            let name = metadata.name().unwrap();
            first_pass.push(name.to_str().unwrap().to_string());
        }
    }
    first_pass.sort_unstable();

    // Verify we got our expected files
    assert_eq!(first_pass.len(), 3);

    // Rewind the iterator
    iter.rewind().expect("Failed to rewind iterator");

    // Second pass - collect all entries again
    let mut second_pass = Vec::new();
    while let Some(chunk) = iter
        .next_entries(&mut buffer)
        .expect("Failed to get next chunk after rewind")
    {
        for result in chunk {
            let metadata = result.expect("Failed to parse entry");
            let name = metadata.name().unwrap();
            second_pass.push(name.to_str().unwrap().to_string());
        }
    }
    second_pass.sort_unstable();

    // Both passes should have the same entries
    assert_eq!(first_pass, second_pass);
    insta::assert_debug_snapshot!(second_pass, @r#"
    [
        "file1.txt",
        "file2.txt",
        "file3.txt",
    ]
    "#);
}
