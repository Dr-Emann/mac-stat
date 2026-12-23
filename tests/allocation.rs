//! Counts allocations, which needs an allocator of its own.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fs::File;

use mac_stat::types::Timespec;
use mac_stat::{BulkBuffer, Changes, MetadataBuffer, selection};

struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.set(ALLOCATIONS.get() + 1);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

selection! { struct Entry { common { name, file_id } } }

// @spec READ-MEM-003, WRITE-APPLY-008
#[test]
fn reads_and_changes_do_not_allocate() {
    let directories = [File::open("/").unwrap(), File::open("/dev").unwrap()];
    let mut buffer = MetadataBuffer::<Entry>::new();
    let mut bulk = BulkBuffer::<Entry>::new();
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/allocation");
    File::create(path).unwrap();
    let before = ALLOCATIONS.get();
    let time = Timespec {
        seconds: 1,
        nanoseconds: 0,
    };
    Changes::new().modified_time(time).apply(path).unwrap();
    let mut count = 0;
    for directory in &directories {
        assert!(
            mac_stat::metadata_at(directory, ".", &mut buffer)
                .unwrap()
                .name()
                .is_some()
        );
        let mut batches = mac_stat::read_directory(directory, &mut bulk);
        while let Some(batch) = batches.next_batch().unwrap() {
            for entry in batch {
                assert!(entry.unwrap().file_id().is_some());
                count += 1;
            }
        }
    }
    assert!(count > 100, "{count}");
    assert_eq!(ALLOCATIONS.get(), before);
}
