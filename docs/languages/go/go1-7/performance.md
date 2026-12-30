# Introduction to Go 1.7: Performance

As always, the changes are so general and varied that precise statements
about performance are difficult to make.
Most programs should run a bit faster,
due to speedups in the garbage collector and
optimizations in the core library.
On x86-64 systems, many programs will run significantly faster,
due to improvements in generated code brought by the
new compiler back end.
As noted above, in our own benchmarks,
the code generation changes alone typically reduce program CPU time by 5-35%.

There have been significant optimizations bringing more than 10% improvements
to implementations in the
[`crypto/sha1`](/pkg/crypto/sha1/),
[`crypto/sha256`](/pkg/crypto/sha256/),
[`encoding/binary`](/pkg/encoding/binary/),
[`fmt`](/pkg/fmt/),
[`hash/adler32`](/pkg/hash/adler32/),
[`hash/crc32`](/pkg/hash/crc32/),
[`hash/crc64`](/pkg/hash/crc64/),
[`image/color`](/pkg/image/color/),
[`math/big`](/pkg/math/big/),
[`strconv`](/pkg/strconv/),
[`strings`](/pkg/strings/),
[`unicode`](/pkg/unicode/),
and
[`unicode/utf16`](/pkg/unicode/utf16/)
packages.

Garbage collection pauses should be significantly shorter than they
were in Go 1.6 for programs with large numbers of idle goroutines,
substantial stack size fluctuation, or large package-level variables.

---
Source: The Go project, https://go.dev/doc/go1.7. Licence: BSD 3-Clause, text CC BY 4.0.
