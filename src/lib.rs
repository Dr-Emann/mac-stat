pub mod attr;
pub mod time;

mod buffer;
mod parse;
mod sys;

#[macro_export]
macro_rules! metadata {
    (
        $vis:vis struct $name:ident<$lifetime:lifetime> {
            $($field_name:ident: $field_type:ty),*
            $(,)?
        }
    ) => {
        $vis struct $name<$lifetime> {
            $($field_name: <$field_type as $crate::attr::Attribute>::Storage<$lifetime>,)*
        }

        impl<$lifetime> $name<$lifetime> {
            $(
                pub fn $field_name(&self) -> <$field_type as $crate::attr::Attribute>::Output<$lifetime> {
                    <$field_type as $crate::attr::Attribute>::convert_storage(&self.$field_name)
                }
            )*
        }
    };
}

crate::metadata! {
    pub struct Basic<'a> {
        name: attr::common::Name,
    }
}
