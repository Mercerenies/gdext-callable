
//! Typed callable functions in `godot_rust`!
//!
//! The built-in `Callable` type in Godot (and, by extension, in
//! `godot_rust`) is untyped. From a Rust perspective, this means that
//! it has the signature `(varargs: &[Variant]) -> Variant`, which
//! results in some tedious arity-checking and type-checking when
//! working with Godot callables. This crate centralizes all of that
//! error handling.

mod error;
mod strict;
mod traits;
mod typed;

pub use error::CallError;
pub use strict::StrictCallableFn;
pub use traits::{ToGodotTuple, FromGodotTuple};
pub use typed::CallableFn;
