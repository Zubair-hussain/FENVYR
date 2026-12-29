//! Fixing errors with a chain of methods. When one fails, the next one runs:
//!
//!   0. compiler  apply the fix the compiler itself marked as safe (no model)
//!   1. patch     show the model only the lines around the error
//!   2. context   add the whole function, related definitions and offline docs
//!   3. loop      let the model try again, reading why each attempt failed
//!
//! Nothing counts as fixed because a model says so. Every change is written,
//! checked with the same tool that found the error, and taken back if the error
//! is still there, a new one appears, or the change only hides the problem.

