
use super::typed::CallableFn;
use super::traits::{ToGodotTuple, FromGodotTuple};

use godot::prelude::*;
use godot::meta::GodotConvert;
use godot::meta::shape::GodotShape;
use godot::meta::conv::ByValue;

use std::ops::{Deref, DerefMut};
use std::fmt::{self, Debug};

/// Newtype wrapper around [`CallableFn`] which deserializes strictly
/// from Godot, rather than allowing type constraints.
///
/// The distinction is significant when taking Rust-side arguments of
/// type `CallableFn`. Consider the following function.
///
/// ```
/// # use gdext_callable::CallableFn;
/// pub fn call_me(func: CallableFn<(), i32>) -> i32 {
///   func.call(())
/// }
/// ```
///
/// By default, Godot's notion of "relaxed" conversion is used, which
/// means the result of the callable is implicitly passed through
/// [`Variant::try_to_relaxed`]. If the `Callable` happens to return a
/// float, it will be truncated. If it returns a Boolean, it will be
/// converted to 0 or 1. Fully incompatible types such as arrays or
/// `nil` will produce a [`ConvertError`].
///
/// On the other hand, consider the following example.
///
/// ```
/// # use gdext_callable::StrictCallableFn;
/// pub fn call_me(func: StrictCallableFn<(), i32>) -> i32 {
///   func.call(())
/// }
/// ```
///
/// Here, the callable *must* return an integer. If the callable
/// returns a float or a Boolean or *any* value which is not,
/// strictly, of integer type, a `ConvertError` is produced.
pub struct StrictCallableFn<A, R>(pub CallableFn<A, R>);

impl<A, R> Clone for StrictCallableFn<A, R> {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl<A, R> Debug for StrictCallableFn<A, R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "StrictCallableFn({:?})", self.0)
  }
}

impl<A, R> Deref for StrictCallableFn<A, R> {
  type Target = CallableFn<A, R>;

  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl<A, R> DerefMut for StrictCallableFn<A, R> {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

impl<A, R> GodotConvert for StrictCallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  type Via = Callable;

  fn godot_shape() -> GodotShape {
    <CallableFn<A, R> as GodotConvert>::godot_shape()
  }
}

/// Conversion *to* Godot is identical to [`CallableFn`].
impl<A, R> ToGodot for StrictCallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  type Pass = ByValue;

  fn to_godot(&self) -> Callable {
    self.0.to_godot()
  }
}

impl<A, R> FromGodot for StrictCallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  fn try_from_godot(callable: Callable) -> Result<Self, ConvertError> {
    let inner = CallableFn::<A, R>::from_callable_strict(callable);
    Ok(Self(inner))
  }
}
