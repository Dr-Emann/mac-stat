//! Code that must not compile, checked as documentation tests.

/// A result cannot be used after the next read overwrites its buffer.
///
/// ```compile_fail,E0499
/// mac_stat::metadata! { struct Entry { common { name } } }
///
/// let mut buffer = mac_stat::Buffer::<Entry>::new();
/// let first = buffer.read("/").unwrap();
/// let second = buffer.read("/dev").unwrap();
/// first.name();
/// ```
// @spec READ-SINGLE-006
struct ResultAfterNextRead;

/// An entry cannot be used after the next batch overwrites its buffer.
///
/// ```compile_fail,E0499
/// mac_stat::metadata! { struct Entry { common { name } } }
///
/// let directory = std::fs::File::open("/").unwrap();
/// let mut buffer = mac_stat::BulkBuffer::<Entry>::new();
/// let mut entries = buffer.read_directory(&directory);
/// let first = entries.next_batch().unwrap().unwrap().next().unwrap().unwrap();
/// let second = entries.next_batch().unwrap();
/// first.name();
/// ```
// @spec READ-BULK-005
struct EntryAfterNextBatch;

/// A buffer for bulk reads needs a type that can be used for them.
///
/// ```compile_fail,E0277
/// mac_stat::metadata! { struct Entry { common { file_id } } }
///
/// let buffer = mac_stat::BulkBuffer::<Entry>::new();
/// ```
// @spec READ-BULK-001
struct BulkBufferWithoutName;
