use std::io;
use std::os::fd::AsRawFd;

use libc::{attrlist, fsetattrlist, setattrlistat};

use crate::catalogue::constants::{AT_FDCWD, ATTR_BIT_MAP_COUNT, FSOPT_NOFOLLOW};
use crate::target::{Links, Target};

/// Sets common attributes, whose values are in the kernel's order with nothing between them.
// @spec WRITE-ERR-001
pub(super) fn write(target: Target<'_>, attributes: u32, values: &[u8]) -> io::Result<()> {
    let mut request = attrlist {
        bitmapcount: ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: attributes,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let request = (&raw mut request).cast();
    // The calls take a pointer to mutable values, but only read them.
    let buffer = values.as_ptr().cast_mut().cast();
    let status = match target {
        Target::Path {
            directory,
            path,
            links,
        } => {
            let directory = directory.map_or(AT_FDCWD, |directory| directory.as_raw_fd());
            let options = match links {
                Links::Follow => 0,
                Links::Itself => FSOPT_NOFOLLOW,
            };
            // SAFETY: the pointers are valid for the call, and `buffer` for reads of the length
            // given.
            unsafe {
                setattrlistat(
                    directory,
                    path.as_ptr(),
                    request,
                    buffer,
                    values.len(),
                    options,
                )
            }
        }
        // SAFETY: as above.
        Target::File(file) => unsafe {
            fsetattrlist(file.as_raw_fd(), request, buffer, values.len(), 0)
        },
    };
    if status != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
