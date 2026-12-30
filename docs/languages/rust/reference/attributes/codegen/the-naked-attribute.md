# Code generation attributes: The naked attribute

The *`naked` [attribute]* prevents the compiler from emitting a function prologue and epilogue for the attributed function --- a *naked function*.

> [!EXAMPLE]
> ```rust
> # #[cfg(target_arch = "x86_64")] {
> /// Adds 3 to the given number.
> // SAFETY: The body respects the "sysv64" calling convention,
> // upholds the signature, and does not fall through.
> #[unsafe(naked)]
> pub extern "sysv64" fn add_n(number: u64) -> u64 {
>     core::arch::naked_asm!(
>         "add rdi, {}",
>         "mov rax, rdi",
>         "ret",
>         const 3,
>     )
> }
> # }
> ```

> [!NOTE]
> The assembly code of a naked function often does not follow the calling convention of any ABI known to the compiler. Such a function should be declared as an [`extern "custom"` function][items.fn.extern.custom].

The `naked` attribute uses the [MetaWord] syntax.

The `naked` attribute may only be applied to [free functions], [associated functions] in an [inherent impl] or [trait impl], and associated functions in a [trait definition] when those functions have a [default definition].

Only the first use of `naked` on a function has effect.

> [!NOTE]
> `rustc` lints against any use following the first.

The `naked` attribute must be marked with [`unsafe`][attributes.safety] because the body must respect the function's calling convention, uphold its signature, and either return or diverge (i.e., not fall through past the end of the assembly code).

The [function body] must consist of exactly one [`naked_asm!`] macro invocation.

The compiler emits no prologue or epilogue for a naked function: the assembly code in the [`naked_asm!`] invocation constitutes its entire body.

On entry the assembly code may assume that the call stack and register state are valid per the function's signature and calling convention.

The compiler may not duplicate the assembly code except when monomorphizing a polymorphic function.

> [!NOTE]
> This guarantee matters for naked functions that define symbols.

The [`unused_variables` lint] is suppressed in naked functions.

The [`inline` attribute] cannot be applied to a naked function.

The [`track_caller` attribute] cannot be applied to a naked function.

The [testing attributes] cannot be applied to a naked function.

The [`target_feature` attribute] cannot be applied to a naked function.

The [`optimize` attribute] cannot be applied to a naked function. (See [attributes.codegen.optimize.naked].)

```rust
use core::arch::naked_asm;
#[optimize(size)] // ERROR: Not allowed on a naked function.
#[unsafe(naked)]
pub extern "C" fn f() {
    naked_asm!("ret")
}
```

A naked function cannot use the ["Rust" ABI].

---
Source: The Rust Reference, https://doc.rust-lang.org/reference/attributes/codegen.html. Licence: MIT or Apache-2.0.
