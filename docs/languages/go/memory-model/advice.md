# Advice

Programs that modify data being simultaneously accessed by multiple goroutines
must serialize such access.

To serialize access, protect the data with channel operations or other synchronization primitives
such as those in the `sync`
and `sync/atomic` packages.

If you must read the rest of this document to understand the behavior of your program,
you are being too clever.

Don't be clever.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
