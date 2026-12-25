use super::if_settable;
use super::rows::Access;

macro_rules! access {
    ($($mark:ident)*) => {
        if_settable!([$($mark)*] { Access::Settable } { Access::ReadOnly })
    };
}

// @spec CAT-TABLE-016
#[test]
fn an_attribute_is_settable_wherever_the_mark_is() {
    assert_eq!(access!(settable), Access::Settable);
    assert_eq!(access!(settable bulk volumes), Access::Settable);
    assert_eq!(access!(bulk settable volumes), Access::Settable);
    assert_eq!(access!(bulk volumes settable), Access::Settable);
}

#[test]
fn an_attribute_without_the_mark_is_read_only() {
    assert_eq!(access!(), Access::ReadOnly);
    assert_eq!(access!(bulk volumes), Access::ReadOnly);
}
