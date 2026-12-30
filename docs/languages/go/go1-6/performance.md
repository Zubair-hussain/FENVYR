# Introduction to Go 1.6: Performance

As always, the changes are so general and varied that precise statements
about performance are difficult to make.
Some programs may run faster, some slower.
On average the programs in the Go 1 benchmark suite run a few percent faster in Go 1.6
than they did in Go 1.5.
The garbage collector's pauses are even lower than in Go 1.5,
especially for programs using
a large amount of memory.

There have been significant optimizations bringing more than 10% improvements
to implementations of the
[`compress/bzip2`](/pkg/compress/bzip2/),
[`compress/gzip`](/pkg/compress/gzip/),
[`crypto/aes`](/pkg/crypto/aes/),
[`crypto/elliptic`](/pkg/crypto/elliptic/),
[`crypto/ecdsa`](/pkg/crypto/ecdsa/), and
[`sort`](/pkg/sort/) packages.

---
Source: The Go project, https://go.dev/doc/go1.6. Licence: BSD 3-Clause, text CC BY 4.0.
