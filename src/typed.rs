
use super::error::CallError;
use super::traits::{ToGodotTuple, FromGodotTuple};

use godot::prelude::*;
use godot::meta::GodotConvert;
use godot::meta::shape::GodotShape;
use godot::meta::conv::ByValue;
use godot::register::info::ParamMetadata;

use std::rc::Rc;
use std::fmt::{self, Debug};
use std::borrow::Cow;

/// A callable whose argument and result types are known.
///
/// In order for this struct to be useful, the argument type `A`
/// should be a tuple of at most twelve elements. For functions of one
/// argument, don't forget the trailing comma. For example,
/// `CallableFn<(i32,), bool>` rather than `CallableFn<i32, bool>`.
///
/// In general, the elements of `A`, as well as the return type `R`,
/// should usually be `ToGodot + FromGodot`.
///
/// A `CallableFn` can be constructed from an untyped Godot `Callable`
/// or from a strongly-typed Rust `Fn`.
///
/// # Strictness
///
/// By default, this struct is converted from Godot callables in
/// non-strict mode (using [`CallableFn::from_callable`] rather than
/// [`CallableFn::from_callable_strict`]). To use a strict callable
/// instead, take an argument of type
/// [`StrictCallableFn`](crate::StrictCallableFn), which is a newtype
/// wrapper around this struct.
pub struct CallableFn<A, R> {
  inner: CallableFnImpl<A, R>,
}

enum CallableFnImpl<A, R> {
  Rust {
    method_name: String,
    inner: Rc<dyn Fn(A) -> R>,
  },
  Godot {
    strict: bool,
    callable: Callable,
  },
}

impl<A, R> CallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  /// Constructs a `CallableFn` from an untyped Godot callable, using
  /// non-strict semantics.
  ///
  /// Godot `Callable` objects are untyped, even if the corresponding
  /// function in GDScript has type annotations. This function will
  /// *always* succeed, as it has no way, in general, to check the
  /// expected types of the Godot-side callable. In the event that a
  /// function of the wrong arity or with the wrong types is
  /// constructed via this function, the resulting `CallableFn` will
  /// produce a [`CallError`] when invoked.
  ///
  /// # Strictness
  ///
  /// This constructor uses Godot's _loose_ notion of type conversion.
  /// As an example, if an object whose Rust-side type is declared to
  /// be `CallableFn<(), i32>` returns a Godot `float` at runtime, the
  /// floating-point value will have its decimal part silently
  /// truncated, rather than producing an error.
  ///
  /// For strict semantics, use
  /// [`from_callable_strict`](CallableFn::from_callable_strict).
  pub fn from_callable(callable: Callable) -> Self {
    Self { inner: CallableFnImpl::Godot { strict: false, callable } }
  }

  /// Constructs a `CallableFn` from an untyped Godot callable, using
  /// non-strict semantics.
  ///
  /// Godot `Callable` objects are untyped, even if the corresponding
  /// function in GDScript has type annotations. This function will
  /// *always* succeed, as it has no way, in general, to check the
  /// expected types of the Godot-side callable. In the event that a
  /// function of the wrong arity or with the wrong types is
  /// constructed via this function, the resulting `CallableFn` will
  /// produce a [`CallError`] when invoked.
  ///
  /// # Strictness
  ///
  /// This constructor uses Godot's _strict_ notion of type conversion.
  /// As an example, if an object whose Rust-side type is declared to
  /// be `CallableFn<(), i32>` returns a Godot `float` at runtime, the
  /// call will produce an error.
  ///
  /// For loose semantics, use
  /// [`from_callable`](CallableFn::from_callable).
  pub fn from_callable_strict(callable: Callable) -> Self {
    Self { inner: CallableFnImpl::Godot { strict: true, callable } }
  }

  /// Constructs a `CallableFn` from a Rust closure. The `method_name`
  /// is used by Godot in debug output. The Rust closure shall take
  /// one argument, which is a tuple, NOT a variable number of
  /// arguments. Pattern matching can be used to make this nearly
  /// unnoticeable.
  ///
  /// ```
  /// # use gdext_callable::CallableFn;
  /// let is_large = CallableFn::from_fn("is_large", |(a,)| a > 100);
  /// assert!(is_large.call((101,)));
  /// ```
  ///
  /// Note: This function requires `F: Fn(A) -> R`, whereas the
  /// equivalent function in `godot_rust` takes `FnMut`. The latter is
  /// a soundness bug
  /// (<https://github.com/godot-rust/gdext/issues/1728>), so this
  /// library intentionally deviates from it. If you need an `FnMut`,
  /// consider wrapping your `FnMut` in a `RefCell` to perform runtime
  /// borrow checking against it.
  pub fn from_fn<F, S>(method_name: S, f: F) -> Self
  where F: 'static + Fn(A) -> R,
        S: Into<Cow<'static, str>> {
    let method_name = method_name.into().into_owned();
    Self { inner: CallableFnImpl::Rust { method_name, inner: Rc::new(f) } }
  }

  /// Coerces the [`CallableFn`] into an untyped callable. If the
  /// `CallableFn` was constructed from a Rust closure (i.e. via
  /// [`CallableFn::from_fn`]) and is called with invalid arguments,
  /// then the call will panic.
  pub fn into_callable(self) -> Callable {
    match self.inner {
      CallableFnImpl::Rust { method_name, inner } => Callable::from_fn(method_name, move |variants| {
        let args = A::try_from_variant_slice(variants)
          .unwrap_or_else(|err| panic!("Invalid arguments {variants:?}: {err}"));
        inner(args)
      }),
      CallableFnImpl::Godot { strict: _, callable } => callable,
    }
  }

  /// Invokes the callable with the given arguments. A `CallError` is
  /// returned if the result type of the Godot callable is not
  /// convertible to the type `R` (taking into account the strictness
  /// level chosen by the constructor). A callable constructed from a
  /// Rust closure with [`CallableFn::from_fn`] is infallible.
  pub fn try_call(&self, args: A) -> Result<R, CallError> {
    match &self.inner {
      CallableFnImpl::Rust { method_name: _, inner } => Ok(inner(args)),
      CallableFnImpl::Godot { strict, callable } => {
        let v = ToGodotTuple::to_variant_vec(&args);
        let res = callable.call(&v);
        let res = try_from_variant_with_strictness(*strict, res)?;
        Ok(res)
      }
    }
  }

  /// Invokes the callable with the given arguments, panicking in the
  /// event of failure.
  ///
  /// See also [`CallableFn::try_call`].
  pub fn call(&self, args: A) -> R {
    self.try_call(args)
      .expect("Function call failed")
  }
}

// Manual impl: No constraints on A or R (derived impl would require
// `Clone` on them)
impl<A, R> Clone for CallableFn<A, R> {
  fn clone(&self) -> Self {
    Self { inner: self.inner.clone() }
  }
}

// Manual impl: No constraints on A or R (derived impl would require
// `Clone` on them)
impl<A, R> Clone for CallableFnImpl<A, R> {
  fn clone(&self) -> Self {
    match self {
      CallableFnImpl::Rust { method_name, inner } => CallableFnImpl::Rust { method_name: method_name.clone(), inner: inner.clone() },
      CallableFnImpl::Godot { strict, callable } => CallableFnImpl::Godot { strict: *strict, callable: callable.clone() },
    }
  }
}

impl<A, R> Debug for CallableFn<A, R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CallableFn")
      .field("inner", &self.inner)
      .finish()
  }
}

impl<A, R> Debug for CallableFnImpl<A, R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CallableFnImpl::Rust { method_name, inner: _ } => write!(f, "<Rust closure {method_name}>"),
      CallableFnImpl::Godot { strict, callable } => write!(f, "<Godot callable (strict={strict} {callable:?})>"),
    }
  }
}

impl<A, R> GodotConvert for CallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  type Via = Callable;

  fn godot_shape() -> GodotShape {
    GodotShape::Builtin {
      variant_type: VariantType::CALLABLE,
      metadata: ParamMetadata::default(),
    }
  }
}

impl<A, R> ToGodot for CallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  type Pass = ByValue;

  fn to_godot(&self) -> Callable {
    self.clone().into_callable()
  }
}

impl<A, R> FromGodot for CallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  fn try_from_godot(callable: Callable) -> Result<Self, ConvertError> {
    Ok(Self::from_callable(callable))
  }
}

fn try_from_variant_with_strictness<T: FromGodot>(strict: bool, variant: Variant) -> Result<T, ConvertError> {
  if strict {
    variant.try_to()
  } else {
    variant.try_to_relaxed()
  }
}
