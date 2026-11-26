
mod error;
mod traits;

pub use error::CallError;
pub use traits::{ToGodotTuple, FromGodotTuple};

use godot::prelude::*;

use std::rc::Rc;
use std::fmt::{self, Debug};
use std::borrow::Cow;

/// A callable whose argument and result types are known.
#[derive(Debug, Clone)]
pub struct CallableFn<A, R> {
  inner: CallableFnImpl<A, R>,
}

#[derive(Clone)]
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

impl<A, R> Debug for CallableFnImpl<A, R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CallableFnImpl::Rust(method_name, _) => write!(f, "<Rust closure {method_name}>"),
      CallableFnImpl::Godot(callable) => write!(f, "Godot({:?})", callable),
    }
  }
}
