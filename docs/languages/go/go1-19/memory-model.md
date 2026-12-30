# Introduction to Go 1.19: Memory Model

The [Go memory model](/ref/mem) has been
[revised](https://research.swtch.com/gomm) to align Go with
the memory model used by C, C++, Java, JavaScript, Rust, and Swift.
Go only provides sequentially consistent atomics, not any of the more relaxed forms found in other languages.
Along with the memory model update,
Go 1.19 introduces [new types in the `sync/atomic` package](#atomic_types)
that make it easier to use atomic values, such as
[atomic.Int64](/pkg/sync/atomic/#Int64)
and
[atomic.Pointer[T]](/pkg/sync/atomic/#Pointer).

---
Source: The Go project, https://go.dev/doc/go1.19. Licence: BSD 3-Clause, text CC BY 4.0.
