# Panic: The panic_handler attribute

The *`panic_handler` attribute* can be applied to a function to define the behavior of panics.

The `panic_handler` attribute can only be applied to a function with signature `fn(&PanicInfo) -> !`.

> [!NOTE]
> The [`PanicInfo`] struct contains information about the location of the panic.

There must be a single `panic_handler` function in the dependency graph.

Below is shown a `panic_handler` function that logs the panic message and then halts the thread.

```rust
#![no_std]

use core::fmt::{self, Write};
use core::panic::PanicInfo;

struct Sink {
    // ..
   _0: (),
}

impl Sink {
    fn new() -> Sink { Sink { _0: () }}
}

impl fmt::Write for Sink {
    fn write_str(&mut self, _: &str) -> fmt::Result { Ok(()) }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut sink = Sink::new();

    // logs "panicked at '$reason', src/main.rs:27:4" to some `sink`
    let _ = writeln!(sink, "{}", info);

    loop {}
}
```

### Standard behavior

`std` provides two different panic handlers:

* `unwind` --- unwinds the stack and is potentially recoverable.
* `abort` ---- aborts the process and is non-recoverable.

Not all targets may provide the `unwind` handler.

> [!NOTE]
> The panic handler used when linking with `std` can be set with the [`-C panic`] CLI flag. The default for most targets is `unwind`.
>
> The standard library's panic behavior can be modified at runtime with the [`std::panic::set_hook`] function.

Linking a [`no_std`] binary, dylib, cdylib, or staticlib will require specifying your own panic handler.

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/panic.html. Licence: MIT or Apache-2.0.
