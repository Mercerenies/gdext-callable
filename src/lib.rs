
mod traits;

use godot::prelude::*;

use std::rc::Rc;
use std::fmt::{self, Debug};

/// A callable whose argument and result types are known.
#[derive(Debug)]
pub struct CallableFn<A, R> {
  inner: CallableFnImpl<A, R>,
}

enum CallableFnImpl<A, R> {
  Rust(Rc<dyn Fn(A) -> R>),
  Godot(Callable),
}

impl<A, R> CallableFn<A, R> {
  pub fn from_callable(callable: Callable) -> Self {
    Self { inner: CallableFnImpl::Godot(callable) }
  }

  pub fn from_fn<F>(f: F) -> Self
  where F: 'static + Fn(A) -> R {
    Self { inner: CallableFnImpl::Rust(Rc::new(f)) }
  }

  pub fn call(args: A) -> R {
    todo!()
  }
}

impl<A, R> Debug for CallableFnImpl<A, R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CallableFnImpl::Rust(_) => write!(f, "<Rust closure>"),
      CallableFnImpl::Godot(callable) => write!(f, "Godot({:?})", callable),
    }
  }
}
