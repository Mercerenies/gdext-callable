
use godot::prelude::*;
use sealed::sealed;

#[sealed]
pub trait ToGodotTuple {
  fn to_variant_vec(this: &Self) -> Vec<Variant>;
}

#[sealed]
pub trait FromGodotTuple
where Self: Sized {
  fn try_from_variant_slice(variants: &[&Variant]) -> Result<Self, ConvertError>;
}

macro_rules! impl_tuple_traits {
  ($($ts: ident),*) => {
    #[sealed]
    impl<$($ts),*> ToGodotTuple for ($($ts,)*)
    where $($ts: ToGodot),* {
      fn to_variant_vec(this: &Self) -> Vec<Variant> {
        #[expect(non_snake_case)]
        let ($($ts,)*) = this;
        vec![$($ts.to_variant()),*]
      }
    }

    #[sealed]
    impl<$($ts),*> FromGodotTuple for ($($ts,)*)
    where $($ts: FromGodot),* {
      fn try_from_variant_slice(variants: &[&Variant]) -> Result<Self, ConvertError> {
        let mut iter = variants.iter();
        Ok(($($ts::try_from_variant(iter.next().unwrap())?,)*))
      }
    }
  }
}

impl_tuple_traits!(A);
