//! Code that must not compile, checked as documentation tests.

/// An attribute that cannot be set has no method.
///
/// ```compile_fail,E0599
/// let changes = mac_stat::Changes::new().file_id(1);
/// ```
// @spec WRITE-COLLECT-001
struct ReadOnlyAttribute;
