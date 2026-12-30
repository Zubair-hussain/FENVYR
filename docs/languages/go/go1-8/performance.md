# Introduction to Go 1.8: Performance

As always, the changes are so general and varied that precise statements
about performance are difficult to make.
Most programs should run a bit faster,
due to speedups in the garbage collector and
optimizations in the standard library.

There have been optimizations to implementations in the
[`bytes`](/pkg/bytes/),
[`crypto/aes`](/pkg/crypto/aes/),
[`crypto/cipher`](/pkg/crypto/cipher/),
[`crypto/elliptic`](/pkg/crypto/elliptic/),
[`crypto/sha256`](/pkg/crypto/sha256/),
[`crypto/sha512`](/pkg/crypto/sha512/),
[`encoding/asn1`](/pkg/encoding/asn1/),
[`encoding/csv`](/pkg/encoding/csv/),
[`encoding/hex`](/pkg/encoding/hex/),
[`encoding/json`](/pkg/encoding/json/),
[`hash/crc32`](/pkg/hash/crc32/),
[`image/color`](/pkg/image/color/),
[`image/draw`](/pkg/image/draw/),
[`math`](/pkg/math/),
[`math/big`](/pkg/math/big/),
[`reflect`](/pkg/reflect/),
[`regexp`](/pkg/regexp/),
[`runtime`](/pkg/runtime/),
[`strconv`](/pkg/strconv/),
[`strings`](/pkg/strings/),
[`syscall`](/pkg/syscall/),
[`text/template`](/pkg/text/template/), and
[`unicode/utf8`](/pkg/unicode/utf8/)
packages.

### Garbage Collector

Garbage collection pauses should be significantly shorter than they
were in Go 1.7, usually under 100 microseconds and often as low as
10 microseconds.
See the
[document on eliminating stop-the-world stack re-scanning](https://github.com/golang/proposal/blob/master/design/17503-eliminate-rescan.md)
for details. More work remains for Go 1.9.

### Defer

The overhead of [deferred
function calls](/ref/spec/#Defer_statements) has been reduced by about half.

### Cgo

The overhead of calls from Go into C has been reduced by about half.

---
Source: The Go project, https://go.dev/doc/go1.8. Licence: BSD 3-Clause, text CC BY 4.0.
