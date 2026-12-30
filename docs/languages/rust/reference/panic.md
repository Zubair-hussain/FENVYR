# Panic

Rust provides a mechanism to prevent a function from returning normally, and instead "panic," which is a response to an error condition that is typically not expected to be recoverable within the context in which the error is encountered.

Some language constructs, such as out-of-bounds [array indexing], panic automatically.

There are also language features that provide a level of control over panic behavior:

* A [_panic handler_][panic handler] defines the behavior of a panic.
* [FFI ABIs](items/functions.md#unwinding) may alter how panics behave.

> [!NOTE]
> The standard library provides the capability to explicitly panic via the [`panic!` macro][panic!].

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/panic.html. Licence: MIT or Apache-2.0.
