
mod error;
mod traits;

pub use error::CallError;
pub use traits::{ToGodotTuple, FromGodotTuple};

use godot::prelude::*;
use godot::meta::GodotConvert;
use godot::meta::shape::GodotShape;
use godot::meta::conv::ByValue;
use godot::register::info::ParamMetadata;

use std::rc::Rc;
use std::fmt::{self, Debug};
use std::borrow::Cow;

/// A callable whose argument and result types are known.
#[derive(Debug)]
pub struct CallableFn<A, R> {
  inner: CallableFnImpl<A, R>,
}

enum CallableFnImpl<A, R> {
  Rust(String, Rc<dyn Fn(A) -> R>),
  Godot(Callable),
}

impl<A, R> CallableFn<A, R>
where A: ToGodotTuple + FromGodotTuple + 'static,
      R: FromGodot + ToGodot + 'static {
  pub fn from_callable(callable: Callable) -> Self {
    Self { inner: CallableFnImpl::Godot(callable) }
  }

  pub fn from_fn<F, S>(method_name: S, f: F) -> Self
  where F: 'static + Fn(A) -> R,
        S: Into<Cow<'static, str>> {
    let method_name = method_name.into().into_owned();
    Self { inner: CallableFnImpl::Rust(method_name, Rc::new(f)) }
  }

  pub fn into_callable(self) -> Callable {
    match self.inner {
      CallableFnImpl::Rust(name, func) => Callable::from_fn(name, move |variants| {
        let args = A::try_from_variant_slice(variants)
          .unwrap_or_else(|err| panic!("Invalid arguments {variants:?}: {err}"));
        func(args)
      }),
      CallableFnImpl::Godot(callable) => callable,
    }
  }

  pub fn try_call(&self, args: A) -> Result<R, CallError> {
    match &self.inner {
      CallableFnImpl::Rust(_, func) => Ok(func(args)),
      CallableFnImpl::Godot(callable) => {
        let v = ToGodotTuple::to_variant_vec(&args);
        let res = callable.call(&v);
        let res = R::try_from_variant(&res)?;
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
      CallableFnImpl::Rust(name, func) => CallableFnImpl::Rust(name.clone(), func.clone()),
      CallableFnImpl::Godot(callable) => CallableFnImpl::Godot(callable.clone()),
    }
  }
}

impl<A, R> Debug for CallableFnImpl<A, R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CallableFnImpl::Rust(method_name, _) => write!(f, "<Rust closure {method_name}>"),
      CallableFnImpl::Godot(callable) => write!(f, "Godot({:?})", callable),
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
