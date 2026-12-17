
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
  pub fn from_callable(callable: Callable) -> Self {
    Self { inner: CallableFnImpl::Godot { strict: false, callable } }
  }

  pub fn from_callable_strict(callable: Callable) -> Self {
    Self { inner: CallableFnImpl::Godot { strict: true, callable } }
  }

  pub fn from_fn<F, S>(method_name: S, f: F) -> Self
  where F: 'static + Fn(A) -> R,
        S: Into<Cow<'static, str>> {
    let method_name = method_name.into().into_owned();
    Self { inner: CallableFnImpl::Rust { method_name, inner: Rc::new(f) } }
  }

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
