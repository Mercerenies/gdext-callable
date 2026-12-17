
use godot::prelude::*;
use sealed::sealed;

/// Sealed trait for tuples of types which, individually, can be
/// converted to Godot variants. This trait is implemented for a tuple
/// type `(T1, T2, ..., Tn)` precisely whenever each `Ti` implements
/// `ToGodot`.
///
/// Due to implementation limitations, this trait is only supported
/// for tuples of up to twelve elements.
#[sealed]
pub trait ToGodotTuple {
  fn to_variant_vec(this: &Self) -> Vec<Variant>;
}

/// Sealed trait for tuples of types which, individually, can be
/// converted from Godot variants. This trait is implemented for a tuple
/// type `(T1, T2, ..., Tn)` precisely whenever each `Ti` implements
/// `FromGodot`.
///
/// Due to implementation limitations, this trait is only supported
/// for tuples of up to twelve elements.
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

#[sealed]
impl ToGodotTuple for () {
  fn to_variant_vec(_this: &Self) -> Vec<Variant> {
    vec![]
  }
}

#[sealed]
impl FromGodotTuple for () {
  fn try_from_variant_slice(_variants: &[&Variant]) -> Result<Self, ConvertError> {
    Ok(())
  }
}

// Impl for up to twelve elements.
impl_tuple_traits!(A);
impl_tuple_traits!(A, B);
impl_tuple_traits!(A, B, C);
impl_tuple_traits!(A, B, C, D);
impl_tuple_traits!(A, B, C, D, E);
impl_tuple_traits!(A, B, C, D, E, F);
impl_tuple_traits!(A, B, C, D, E, F, G);
impl_tuple_traits!(A, B, C, D, E, F, G, H);
impl_tuple_traits!(A, B, C, D, E, F, G, H, I);
impl_tuple_traits!(A, B, C, D, E, F, G, H, I, J);
impl_tuple_traits!(A, B, C, D, E, F, G, H, I, J, K);
impl_tuple_traits!(A, B, C, D, E, F, G, H, I, J, K, L);
