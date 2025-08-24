use std::time::SystemTime;

/// A high-precision file timestamp that preserves exact nanosecond values
/// from the filesystem.
///
/// This type provides round-trip fidelity for file timestamps, preserving
/// the exact values returned by the system. It can be converted to and from
/// `SystemTime` for interoperability, though some precision may be lost
/// depending on the platform's `SystemTime` implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileTime {
    /// Seconds since the Unix epoch (1970-01-01 00:00:00 UTC)
    pub seconds: i64,
    /// Nanoseconds component (0 to 999_999_999)
    pub nanoseconds: u32,
}

impl FileTime {
    /// Creates a new `FileTime` from seconds and nanoseconds.
    ///
    /// # Panics
    ///
    /// Panics if `nanoseconds >= 1_000_000_000`.
    pub const fn new(seconds: i64, nanoseconds: u32) -> Self {
        assert!(
            nanoseconds < 1_000_000_000,
            "nanoseconds must be less than 1 billion"
        );
        Self {
            seconds,
            nanoseconds,
        }
    }

    /// Creates a `FileTime` representing the Unix epoch (1970-01-01 00:00:00 UTC).
    pub const fn unix_epoch() -> Self {
        Self::new(0, 0)
    }

    /// Returns the duration since the Unix epoch.
    ///
    /// # Errors
    ///
    /// Returns an error if this `FileTime` represents a time before the Unix epoch.
    pub fn duration_since_epoch(&self) -> Result<std::time::Duration, ()> {
        if self.seconds < 0 {
            Err(())
        } else {
            Ok(std::time::Duration::new(
                self.seconds as u64,
                self.nanoseconds,
            ))
        }
    }
}

impl From<libc::timespec> for FileTime {
    fn from(ts: libc::timespec) -> Self {
        Self {
            seconds: ts.tv_sec.into(),
            nanoseconds: ts.tv_nsec.try_into().unwrap(),
        }
    }
}

impl From<FileTime> for libc::timespec {
    fn from(ft: FileTime) -> Self {
        Self {
            tv_sec: ft.seconds as libc::time_t,
            tv_nsec: ft.nanoseconds as libc::c_long,
        }
    }
}

impl From<SystemTime> for FileTime {
    /// Converts from `SystemTime` to `FileTime`.
    ///
    /// This conversion may lose precision if the platform's `SystemTime`
    /// has lower resolution than nanoseconds.
    fn from(st: SystemTime) -> Self {
        match st.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(duration) => Self {
                seconds: duration.as_secs() as i64,
                nanoseconds: duration.subsec_nanos(),
            },
            Err(e) => {
                // Time before Unix epoch
                let duration = e.duration();
                let mut seconds = -(duration.as_secs() as i64);
                let mut nanoseconds = 1_000_000_000u32.saturating_sub(duration.subsec_nanos());
                if nanoseconds == 1_000_000_000 {
                    nanoseconds = 0;
                } else {
                    seconds -= 1;
                }
                Self {
                    seconds,
                    nanoseconds,
                }
            }
        }
    }
}

impl TryFrom<FileTime> for SystemTime {
    type Error = ();

    /// Converts from `FileTime` to `SystemTime`.
    ///
    /// # Errors
    ///
    /// Returns an error if the `FileTime` represents a time that cannot
    /// be represented by `SystemTime` on this platform.
    fn try_from(ft: FileTime) -> Result<Self, Self::Error> {
        match ft.duration_since_epoch() {
            Ok(duration) => Ok(SystemTime::UNIX_EPOCH + duration),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let ft = FileTime::new(1234567890, 123456789);
        assert_eq!(ft.seconds, 1234567890);
        assert_eq!(ft.nanoseconds, 123456789);
    }

    #[test]
    #[should_panic]
    fn test_new_invalid_nanoseconds() {
        FileTime::new(0, 1_000_000_000);
    }

    #[test]
    fn test_unix_epoch() {
        let epoch = FileTime::unix_epoch();
        assert_eq!(epoch.seconds, 0);
        assert_eq!(epoch.nanoseconds, 0);
    }

    #[test]
    fn test_libc_timespec_roundtrip() {
        let original = FileTime::new(1234567890, 123456789);
        let timespec: libc::timespec = original.into();
        let roundtrip: FileTime = timespec.into();
        assert_eq!(original, roundtrip);
    }

    #[test]
    fn test_system_time_conversion() {
        let now = SystemTime::now();
        let file_time = FileTime::from(now);
        let back_to_system_time = SystemTime::try_from(file_time).unwrap();

        // Should be very close (within a few milliseconds due to precision differences)
        let diff = now
            .duration_since(back_to_system_time)
            .or_else(|_| back_to_system_time.duration_since(now))
            .unwrap();

        assert!(diff.as_millis() < 1000); // Within 1 second should be plenty
    }

    #[test]
    fn test_system_time_before_epoch() {
        let before_epoch = SystemTime::UNIX_EPOCH - std::time::Duration::from_secs(1);
        let file_time = FileTime::from(before_epoch);
        assert_eq!(file_time.seconds, -1);
        assert_eq!(file_time.nanoseconds, 0);

        let before_epoch = before_epoch - std::time::Duration::from_nanos(1);
        let file_time = FileTime::from(before_epoch);
        assert_eq!(file_time.seconds, -2);
        assert_eq!(file_time.nanoseconds, 999_999_999);
    }
}
