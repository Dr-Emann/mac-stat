use mac_stat::Attribute;

// @spec CAT-MARK-001, CAT-MARK-002
#[test]
fn importing_a_marker_leaves_its_name_free() {
    use mac_stat::common::name;
    let bit = name::BIT;
    let name = "a variable";
    assert_eq!((bit, name), (1, "a variable"));
}
