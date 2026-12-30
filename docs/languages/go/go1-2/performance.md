# Introduction to Go 1.2: Performance

There are a number of significant performance improvements in the standard library; here are a few of them.

  - The [`compress/bzip2`](/pkg/compress/bzip2/)
    decompresses about 30% faster.
  - The [`crypto/des`](/pkg/crypto/des/) package
    is about five times faster.
  - The [`encoding/json`](/pkg/encoding/json/) package
    encodes about 30% faster.
  - Networking performance on Windows and BSD systems is about 30% faster through the use
    of an integrated network poller in the runtime, similar to what was done for Linux and OS X
    in Go 1.1.

---
Source: The Go project, https://go.dev/doc/go1.2. Licence: BSD 3-Clause, text CC BY 4.0.
