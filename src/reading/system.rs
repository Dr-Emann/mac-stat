use std::ffi::CStr;
use std::io;
use std::mem::MaybeUninit;
use std::os::fd::{AsRawFd, BorrowedFd};

use crate::Metadata;
use crate::catalogue::constants::{
    AT_FDCWD, ATTR_BIT_MAP_COUNT, FSOPT_ATTR_CMN_EXTENDED, FSOPT_NOFOLLOW, FSOPT_PACK_INVAL_ATTRS,
    FSOPT_REPORT_FULLSIZE, attrlist, fgetattrlist, getattrlistat, getattrlistbulk,
};
use crate::metadata::check::{ReadKind, check};
use crate::metadata::declaration::Declaration;
use crate::metadata::layout::{Masks, requested};

const OPTIONS: u32 = FSOPT_PACK_INVAL_ATTRS | FSOPT_ATTR_CMN_EXTENDED;
const SINGLE_OPTIONS: u32 = OPTIONS | FSOPT_REPORT_FULLSIZE;

/// Whether a read of a symbolic link reads the link or its target.
#[derive(Debug, Clone, Copy)]
pub(super) enum Links {
    Follow,
    Read,
}

/// The object to read.
#[derive(Debug, Clone, Copy)]
pub(super) enum Target<'a> {
    Path {
        /// The directory a relative path starts from, or the working directory.
        directory: Option<BorrowedFd<'a>>,
        path: &'a CStr,
        links: Links,
    },
    File(BorrowedFd<'a>),
}

// @spec READ-REQ-001
fn request<D: Declaration>() -> attrlist {
    let Masks {
        common,
        volume,
        directory,
        file,
        extended,
    } = requested::<D>();
    attrlist {
        bitmapcount: ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: common,
        volattr: volume,
        dirattr: directory,
        fileattr: file,
        forkattr: extended,
    }
}

/// Returns the length of a result, or an error if the result did not fit in `capacity`.
// @spec READ-SINGLE-008
#[inline]
pub fn checked_length(reported: u32, capacity: usize) -> io::Result<usize> {
    match usize::try_from(reported) {
        Ok(length) if length <= capacity => Ok(length),
        Ok(_) | Err(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the attributes returned by the system are larger than expected",
        )),
    }
}

/// Checks the bytes of an entry, as [`check`] does, with an error callers can handle.
// @spec READ-ERR-004
pub fn metadata_or_error<D: Declaration>(
    bytes: &mut [u8],
    read: ReadKind,
) -> io::Result<Metadata<'_, D>> {
    Ok(check(bytes, read)?)
}

/// Reads the attributes that `D` declares into `memory`, and returns the part the system wrote.
// @spec READ-ERR-001, READ-MEM-002
pub(super) fn read_one<'m, D: Declaration>(
    target: Target<'_>,
    memory: &'m mut [MaybeUninit<u8>],
) -> io::Result<&'m mut [u8]> {
    let mut request = request::<D>();
    let request = (&raw mut request).cast();
    let buffer = memory.as_mut_ptr();
    let status = match target {
        Target::Path {
            directory,
            path,
            links,
        } => {
            let directory = directory.map_or(AT_FDCWD, |directory| directory.as_raw_fd());
            let options = match links {
                Links::Follow => SINGLE_OPTIONS,
                Links::Read => SINGLE_OPTIONS | FSOPT_NOFOLLOW,
            };
            // SAFETY: the pointers are valid for the call, and `buffer` for writes of the length
            // given.
            unsafe {
                getattrlistat(
                    directory,
                    path.as_ptr(),
                    request,
                    buffer.cast(),
                    memory.len(),
                    options.into(),
                )
            }
        }
        // SAFETY: as above.
        Target::File(file) => unsafe {
            fgetattrlist(
                file.as_raw_fd(),
                request,
                buffer.cast(),
                memory.len(),
                SINGLE_OPTIONS,
            )
        },
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    let Some(length) = memory.first_chunk::<4>() else {
        return Err(io::ErrorKind::InvalidData.into());
    };
    // SAFETY: a successful call writes at least the length of the result.
    let length = u32::from_ne_bytes(length.map(|byte| unsafe { byte.assume_init() }));
    let length = checked_length(length, memory.len())?;
    // SAFETY: a successful call writes as many bytes as it reports, up to the size of the buffer.
    Ok(unsafe { memory[..length].assume_init_mut() })
}

/// Reads the next entries of a directory into `memory`, and returns how many there are.
///
/// On success, `memory` starts with that many consecutive entries, each beginning with its length
/// and initialized for that length.
// @spec READ-ERR-001
pub(super) fn read_many<D: Declaration>(
    directory: BorrowedFd<'_>,
    memory: &mut [MaybeUninit<u8>],
) -> io::Result<u32> {
    let mut request = request::<D>();
    // SAFETY: the pointers are valid for the call, and `memory` for writes of the length given.
    let count = unsafe {
        getattrlistbulk(
            directory.as_raw_fd(),
            (&raw mut request).cast(),
            memory.as_mut_ptr().cast(),
            memory.len(),
            OPTIONS.into(),
        )
    };
    u32::try_from(count).map_err(|_| io::Error::last_os_error())
}
