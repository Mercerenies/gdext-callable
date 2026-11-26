
use godot::prelude::*;
use sealed::sealed;
use tuple_list::{TupleList, Tuple};

trait ToGodotTupleList {
  // For efficiency, build the vec up in reverse and reverse it at the end.
  fn to_variant_vec_reversed(this: &Self) -> Vec<Variant>;

  fn to_variant_vec(this: &Self) -> Vec<Variant> {
    let mut v = Self::to_variant_vec_reversed(this);
    v.reverse();
    v
  }
}

trait FromGodotTupleList
where Self: Sized {
  fn try_from_variant_slice(variants: &[Variant]) -> Result<Self, ConvertError>;
}

#[sealed]
pub trait ToGodotTuple {
  fn to_variant_vec(this: &Self) -> Vec<Variant>;
}

#[sealed]
pub trait FromGodotTuple
where Self: Sized {
  fn from_variant_slice(variants: &[Variant]) -> Result<Self, ConvertError>;
}

impl ToGodotTupleList for () {
  fn to_variant_vec_reversed(_: &Self) -> Vec<Variant> {
    vec![]
  }
}

impl<A, B> ToGodotTupleList for (A, B)
where A: ToGodot,
      B: ToGodotTupleList {
  fn to_variant_vec_reversed((a, b): &(A, B)) -> Vec<Variant> {
    let mut v = B::to_variant_vec_reversed(b);
    v.push(a.to_variant());
    v
  }
}

impl FromGodotTupleList for () {
  fn try_from_variant_slice(_: &[Variant]) -> Result<Self, ConvertError> {
    Ok(())
  }
}

impl<A, B> FromGodotTupleList for (A, B)
where A: FromGodot,
      B: FromGodotTupleList {
  fn try_from_variant_slice(variants: &[Variant]) -> Result<Self, ConvertError> {
    let a = A::try_from_variant(&variants[0])?;
    let b = B::try_from_variant_slice(&variants[1..])?;
    Ok((a, b))
  }
}

#[sealed]
impl<T> ToGodotTuple for T
where T: Tuple,
      <T as Tuple>::TupleList: ToGodotTupleList {
  fn to_variant_vec(this: &Self) -> Vec<Variant> {
    <T::TupleList as ToGodotTupleList>::to_variant_vec(&this.into_tuple_list())
  }
}
