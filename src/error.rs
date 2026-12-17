
use godot::meta::error::ConvertError;
use thiserror::Error;

use std::error::{Error as StdError};
use std::fmt::{self, Display};

/// Error which occurs during a Godot function call.
#[derive(Debug)]
pub struct CallError {
  inner: CallErrorImpl,
}

#[derive(Debug, Error)]
enum CallErrorImpl {
  #[error("{0}")]
  ConvertError(#[from] ConvertError),
}

impl Display for CallError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.inner)
  }
}

impl StdError for CallError {
  fn source(&self) -> Option<&(dyn StdError + 'static)> {
    self.inner.source()
  }
}

impl From<ConvertError> for CallError {
  fn from(err: ConvertError) -> Self {
    CallError {
      inner: CallErrorImpl::from(err),
    }
  }
}
