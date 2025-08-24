use crate::bitflags::Metadata;
use crate::metadata::FileMetadata;
use crate::sys::{metadata_to_attrlist, safe_fgetattrlist, safe_getattrlist};
use std::ffi::CStr;
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::path::Path;

/// A reusable buffer for attribute operations.
///
/// This buffer can be used across multiple `get_file_metadata` and
/// `iter_dir_metadata` calls for efficiency. The buffer grows as needed
/// to accommodate the requested attributes.
pub struct AttributeBuffer {
    buffer: Vec<u8>,
}

impl AttributeBuffer {
    /// Creates a new `AttributeBuffer` with default capacity.
    pub fn new() -> Self {
        Self {
            // Start with a reasonable size for most attribute requests
            buffer: vec![0; 4096],
        }
    }

    /// Creates a new `AttributeBuffer` with the specified initial capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            buffer: vec![0; capacity.max(64)], // Minimum 64 bytes
        }
    }

    /// Gets metadata for a single file using a path.
    pub fn get_file_metadata<P: AsRef<Path>>(
        &mut self,
        path: P,
        request: Metadata,
    ) -> io::Result<FileMetadata<'_>> {
        let path_cstr = path_to_cstring(path.as_ref())?;
        self.get_file_metadata_cstr(&path_cstr, request)
    }

    /// Gets metadata for a single file using a `CStr` path.
    ///
    /// This is more efficient if you already have a `CStr`.
    pub fn get_file_metadata_cstr(
        &mut self,
        path: &CStr,
        request: Metadata,
    ) -> io::Result<FileMetadata<'_>> {
        let attrlist = metadata_to_attrlist(request);

        // Try with current buffer size, grow if needed
        loop {
            match safe_getattrlist(path, &attrlist, &mut self.buffer) {
                Ok(used_length) => {
                    return Ok(FileMetadata {
                        buffer: &self.buffer[..used_length],
                        request,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::InvalidInput => {
                    // Buffer too small, double it and try again
                    self.buffer.resize(self.buffer.len() * 2, 0);
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Gets metadata for a single file using a file descriptor.
    pub fn get_file_metadata_fd<F: AsFd>(
        &mut self,
        fd: F,
        request: Metadata,
    ) -> io::Result<FileMetadata<'_>> {
        let borrowed_fd: BorrowedFd = fd.as_fd();
        let raw_fd = borrowed_fd.as_raw_fd();
        let attrlist = metadata_to_attrlist(request);

        // Try with current buffer size, grow if needed
        loop {
            match safe_fgetattrlist(raw_fd, &attrlist, &mut self.buffer) {
                Ok(used_length) => {
                    return Ok(FileMetadata {
                        buffer: &self.buffer[..used_length],
                        request,
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::InvalidInput => {
                    // Buffer too small, double it and try again
                    self.buffer.resize(self.buffer.len() * 2, 0);
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
    }
}

impl Default for AttributeBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Converts a `Path` to a `CString`, handling the conversion safely.
fn path_to_cstring(path: &Path) -> io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;

    let bytes = path.as_os_str().as_bytes();
    std::ffi::CString::new(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains null bytes"))
}
