//! Sets attributes.

mod system;

use std::fmt::{self, Debug};
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::Path;

use zerocopy::{FromBytes, Immutable, IntoBytes};

use crate::catalogue::rows::{Access, rows};
use crate::catalogue::{table, value_type};
use crate::target::{Links, Target, with_path};
use crate::{Attribute, Section};

/// The total size of the values of every attribute that can be set.
const CAPACITY: usize = {
    let rows = rows(Section::Common);
    let mut size = 0;
    let mut index = 0;
    while index < rows.len() {
        match rows[index].access {
            Access::Settable => size += rows[index].size,
            Access::ReadOnly => {}
        }
        index += 1;
    }
    size
};

/// Attributes to set on files, directories, and other objects.
///
/// There is a method for each attribute that can be set, which adds it with a new value.
/// Attributes that are not added keep their values.
///
/// The changes are made by one system call, and can be applied to any number of objects.
///
/// # Errors
///
/// The methods that apply the changes return the system's error if it refuses any of them.
/// Whether the others then take effect is not documented by the system, so do not depend on it.
///
/// # Examples
///
/// ```
/// use mac_stat::Changes;
/// use mac_stat::types::{FileFlags, Timespec};
///
/// # let path = std::env::temp_dir().join("mac-stat-changes-example");
/// # std::fs::write(&path, "")?;
/// let changes = Changes::new()
///     .modified_time(Timespec { seconds: 1_000_000_000, nanoseconds: 0 })
///     .flags(FileFlags::UF_HIDDEN);
/// changes.apply(&path)?;
/// # std::fs::remove_file(&path)?;
/// # Ok::<(), std::io::Error>(())
/// ```
// @spec WRITE-COLLECT-005, WRITE-ERR-003
#[derive(Clone, Copy)]
#[must_use = "changes have no effect until they are applied"]
pub struct Changes {
    /// The attributes that have been added.
    added: u32,
    /// The size of their values.
    length: usize,
    /// Their values, in the kernel's order and with nothing between them, followed by zeros.
    values: [u8; CAPACITY],
}

impl Changes {
    /// Creates a set of changes with no attributes.
    pub const fn new() -> Self {
        Self {
            added: 0,
            length: 0,
            values: [0; CAPACITY],
        }
    }

    /// Changes the object at a path.
    ///
    /// If the path ends in a symbolic link, this changes the link's target.
    // @spec WRITE-APPLY-001, WRITE-APPLY-005, WRITE-APPLY-006, WRITE-APPLY-007, WRITE-APPLY-008
    pub fn apply(&self, path: impl AsRef<Path>) -> io::Result<()> {
        self.apply_path(None, path.as_ref(), Links::Follow)
    }

    /// Changes the object at a path.
    ///
    /// If the path ends in a symbolic link, this changes the link itself.
    // @spec WRITE-APPLY-002, WRITE-APPLY-005, WRITE-APPLY-006, WRITE-APPLY-007, WRITE-APPLY-008
    pub fn apply_symlink(&self, path: impl AsRef<Path>) -> io::Result<()> {
        self.apply_path(None, path.as_ref(), Links::Itself)
    }

    /// Changes the object at a path relative to an open directory.
    ///
    /// If the path ends in a symbolic link, this changes the link's target.
    // @spec WRITE-APPLY-003, WRITE-APPLY-005, WRITE-APPLY-006, WRITE-APPLY-007, WRITE-APPLY-008
    pub fn apply_at(&self, directory: impl AsFd, path: impl AsRef<Path>) -> io::Result<()> {
        self.apply_path(Some(directory.as_fd()), path.as_ref(), Links::Follow)
    }

    /// Changes the object at a path relative to an open directory.
    ///
    /// If the path ends in a symbolic link, this changes the link itself.
    // @spec WRITE-APPLY-003, WRITE-APPLY-005, WRITE-APPLY-006, WRITE-APPLY-007, WRITE-APPLY-008
    pub fn apply_symlink_at(&self, directory: impl AsFd, path: impl AsRef<Path>) -> io::Result<()> {
        self.apply_path(Some(directory.as_fd()), path.as_ref(), Links::Itself)
    }

    /// Changes an open file or directory, even if it was opened only for reading.
    // @spec WRITE-APPLY-004, WRITE-APPLY-005, WRITE-APPLY-006, WRITE-APPLY-007, WRITE-APPLY-008
    pub fn apply_fd(&self, file: impl AsFd) -> io::Result<()> {
        self.apply_to(Target::File(file.as_fd()))
    }

    fn apply_path(
        &self,
        directory: Option<BorrowedFd<'_>>,
        path: &Path,
        links: Links,
    ) -> io::Result<()> {
        with_path(directory, path, links, |target| self.apply_to(target))
    }

    fn apply_to(&self, target: Target<'_>) -> io::Result<()> {
        system::write(target, self.added, &self.values[..self.length])
    }

    /// Returns the position of the value of `A`, or where it belongs if it has not been added.
    #[inline]
    fn position<A: Attribute>(&self) -> usize {
        rows(Section::Common)
            .iter()
            .take_while(|row| row.bit != A::BIT)
            .filter(|row| self.added & row.bit != 0)
            .map(|row| row.size)
            .sum()
    }

    // @spec WRITE-COLLECT-002, WRITE-COLLECT-003
    #[inline]
    fn with<A: Attribute<Value: IntoBytes + Immutable + Sized>>(mut self, value: A::Value) -> Self {
        let value = value.as_bytes();
        let start = self.position::<A>();
        let end = start + value.len();
        if self.added & A::BIT == 0 {
            self.values.copy_within(start..self.length, end);
            self.added |= A::BIT;
            self.length += value.len();
        }
        self.values[start..end].copy_from_slice(value);
        self
    }

    fn get<A: Attribute<Value: FromBytes + Sized>>(&self) -> Option<A::Value> {
        if self.added & A::BIT == 0 {
            return None;
        }
        let (value, _) = A::Value::read_from_prefix(&self.values[self.position::<A>()..]).ok()?;
        Some(value)
    }
}

impl Default for Changes {
    fn default() -> Self {
        Self::new()
    }
}

macro_rules! define_setter {
    ({$($meta:tt)*} $name:ident $value:tt [settable $($mark:ident)*]) => {
        $($meta)*
        #[inline]
        pub fn $name(self, value: value_type!($value)) -> Self {
            self.with::<crate::common::$name>(value)
        }
    };
    ({$($meta:tt)*} $name:ident $value:tt [$($mark:ident)*]) => {};
}

macro_rules! debug_field {
    ($self:ident $output:ident $name:ident [settable $($mark:ident)*]) => {
        if let Some(value) = $self.get::<crate::common::$name>() {
            $output.field(stringify!($name), &value);
        }
    };
    ($self:ident $output:ident $name:ident [$($mark:ident)*]) => {};
}

// @spec WRITE-COLLECT-001, WRITE-COLLECT-004, WRITE-COLLECT-006, WRITE-API-002
macro_rules! define_setters {
    ({} common {
        $(
            $(#[$meta:meta])*
            $name:ident $(/ $bytes:ident)?: $constant:ident => $value:tt [$($mark:ident)*];
        )*
    } $($other:ident $rows:tt)*) => {
        #[allow(deprecated)]
        impl Changes {
            $(define_setter!({$(#[$meta])*} $name $value [$($mark)*]);)*
        }

        #[allow(deprecated)]
        impl Debug for Changes {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let mut output = f.debug_struct("Changes");
                $(debug_field!(self output $name [$($mark)*]);)*
                output.finish()
            }
        }
    };
}

table::catalogue!(define_setters! {});
