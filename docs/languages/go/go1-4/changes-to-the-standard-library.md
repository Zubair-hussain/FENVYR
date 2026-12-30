# Introduction to Go 1.4: Changes to the standard library

### New packages

There are no new packages in this release.

### Major changes to the library

#### bufio.Scanner

The [`Scanner`](/pkg/bufio/#Scanner) type in the
[`bufio`](/pkg/bufio/) package
has had a bug fixed that may require changes to custom
[`split functions`](/pkg/bufio/#SplitFunc).
The bug made it impossible to generate an empty token at EOF; the fix
changes the end conditions seen by the split function.
Previously, scanning stopped at EOF if there was no more data.
As of 1.4, the split function will be called once at EOF after input is exhausted,
so the split function can generate a final empty token
as the documentation already promised.

_Updating_: Custom split functions may need to be modified to
handle empty tokens at EOF as desired.

#### syscall

The [`syscall`](/pkg/syscall/) package is now frozen except
for changes needed to maintain the core repository.
In particular, it will no longer be extended to support new or different system calls
that are not used by the core.
The reasons are described at length in [a
separate document](/s/go1.4-syscall).

A new subrepository, [golang.org/x/sys](https://golang.org/x/sys),
has been created to serve as the location for new developments to support system
calls on all kernels.
It has a nicer structure, with three packages that each hold the implementation of
system calls for one of
[Unix](https://godoc.org/golang.org/x/sys/unix),
[Windows](https://godoc.org/golang.org/x/sys/windows) and
[Plan 9](https://godoc.org/golang.org/x/sys/plan9).
These packages will be curated more generously, accepting all reasonable changes
that reflect kernel interfaces in those operating systems.
See the documentation and the article mentioned above for more information.

_Updating_: Existing programs are not affected as the `syscall`
package is largely unchanged from the 1.3 release.
Future development that requires system calls not in the `syscall` package
should build on `golang.org/x/sys` instead.

### Minor changes to the library

The following list summarizes a number of minor changes to the library, mostly additions.
See the relevant package documentation for more information about each change.

  - The [`archive/zip`](/pkg/archive/zip/) package's
    [`Writer`](/pkg/archive/zip/#Writer) now supports a
    [`Flush`](/pkg/archive/zip/#Writer.Flush) method.
  - The [`compress/flate`](/pkg/compress/flate/),
    [`compress/gzip`](/pkg/compress/gzip/),
    and [`compress/zlib`](/pkg/compress/zlib/)
    packages now support a `Reset` method
    for the decompressors, allowing them to reuse buffers and improve performance.
    The [`compress/gzip`](/pkg/compress/gzip/) package also has a
    [`Multistream`](/pkg/compress/gzip/#Reader.Multistream) method to control support
    for multistream files.
  - The [`crypto`](/pkg/crypto/) package now has a
    [`Signer`](/pkg/crypto/#Signer) interface, implemented by the
    `PrivateKey` types in
    [`crypto/ecdsa`](/pkg/crypto/ecdsa) and
    [`crypto/rsa`](/pkg/crypto/rsa).
  - The [`crypto/tls`](/pkg/crypto/tls/) package
    now supports ALPN as defined in [RFC 7301](https://tools.ietf.org/html/rfc7301).
  - The [`crypto/tls`](/pkg/crypto/tls/) package
    now supports programmatic selection of server certificates
    through the new [`CertificateForName`](/pkg/crypto/tls/#Config.CertificateForName) function
    of the [`Config`](/pkg/crypto/tls/#Config) struct.
  - Also in the crypto/tls package, the server now supports
    [TLS\_FALLBACK\_SCSV](https://tools.ietf.org/html/draft-ietf-tls-downgrade-scsv-00)
    to help clients detect fallback attacks.
    (The Go client does not support fallback at all, so it is not vulnerable to
    those attacks.)
  - The [`database/sql`](/pkg/database/sql/) package can now list all registered
    [`Drivers`](/pkg/database/sql/#Drivers).
  - The [`debug/dwarf`](/pkg/debug/dwarf/) package now supports
    [`UnspecifiedType`](/pkg/debug/dwarf/#UnspecifiedType)s.
  - In the [`encoding/asn1`](/pkg/encoding/asn1/) package,
    optional elements with a default value will now only be omitted if they have that value.
  - The [`encoding/csv`](/pkg/encoding/csv/) package no longer
    quotes empty strings but does quote the end-of-data marker `\.` (backslash dot).
    This is permitted by the definition of CSV and allows it to work better with Postgres.
  - The [`encoding/gob`](/pkg/encoding/gob/) package has been rewritten to eliminate
    the use of unsafe operations, allowing it to be used in environments that do not permit use of the
    [`unsafe`](/pkg/unsafe/) package.
    For typical uses it will be 10-30% slower, but the delta is dependent on the type of the data and
    in some cases, especially involving arrays, it can be faster.
    There is no functional change.
  - The [`encoding/xml`](/pkg/encoding/xml/) package's
    [`Decoder`](/pkg/encoding/xml/#Decoder) can now report its input offset.
  - In the [`fmt`](/pkg/fmt/) package,
    formatting of pointers to maps has changed to be consistent with that of pointers
    to structs, arrays, and so on.
    For instance, `&map[string]int{"one":` `1}` now prints by default as
    `&map[one:` `1]` rather than as a hexadecimal pointer value.
  - The [`image`](/pkg/image/) package's
    [`Image`](/pkg/image/#Image)
    implementations like
    [`RGBA`](/pkg/image/#RGBA) and
    [`Gray`](/pkg/image/#Gray) have specialized
    [`RGBAAt`](/pkg/image/#RGBA.RGBAAt) and
    [`GrayAt`](/pkg/image/#Gray.GrayAt) methods alongside the general
    [`At`](/pkg/image/#Image.At) method.
  - The [`image/png`](/pkg/image/png/) package now has an
    [`Encoder`](/pkg/image/png/#Encoder)
    type to control the compression level used for encoding.
  - The [`math`](/pkg/math/) package now has a
    [`Nextafter32`](/pkg/math/#Nextafter32) function.
  - The [`net/http`](/pkg/net/http/) package's
    [`Request`](/pkg/net/http/#Request) type
    has a new [`BasicAuth`](/pkg/net/http/#Request.BasicAuth) method
    that returns the username and password from authenticated requests using the
    HTTP Basic Authentication
    Scheme.
  - The [`net/http`](/pkg/net/http/) package's
    [`Transport`](/pkg/net/http/#Request) type
    has a new [`DialTLS`](/pkg/net/http/#Transport.DialTLS) hook
    that allows customizing the behavior of outbound TLS connections.
  - The [`net/http/httputil`](/pkg/net/http/httputil/) package's
    [`ReverseProxy`](/pkg/net/http/httputil/#ReverseProxy) type
    has a new field,
    [`ErrorLog`](/pkg/net/http/#ReverseProxy.ErrorLog), that
    provides user control of logging.
  - The [`os`](/pkg/os/) package
    now implements symbolic links on the Windows operating system
    through the [`Symlink`](/pkg/os/#Symlink) function.
    Other operating systems already have this functionality.
    There is also a new [`Unsetenv`](/pkg/os/#Unsetenv) function.
  - The [`reflect`](/pkg/reflect/) package's
    [`Type`](/pkg/reflect/#Type) interface
    has a new method, [`Comparable`](/pkg/reflect/#type.Comparable),
    that reports whether the type implements general comparisons.
  - Also in the [`reflect`](/pkg/reflect/) package, the
    [`Value`](/pkg/reflect/#Value) interface is now three instead of four words
    because of changes to the implementation of interfaces in the runtime.
    This saves memory but has no semantic effect.
  - The [`runtime`](/pkg/runtime/) package
    now implements monotonic clocks on Windows,
    as it already did for the other systems.
  - The [`runtime`](/pkg/runtime/) package's
    [`Mallocs`](/pkg/runtime/#MemStats.Mallocs) counter
    now counts very small allocations that were missed in Go 1.3.
    This may break tests using [`ReadMemStats`](/pkg/runtime/#ReadMemStats)
    or [`AllocsPerRun`](/pkg/testing/#AllocsPerRun)
    due to the more accurate answer.
  - In the [`runtime`](/pkg/runtime/) package,
    an array [`PauseEnd`](/pkg/runtime/#MemStats.PauseEnd)
    has been added to the
    [`MemStats`](/pkg/runtime/#MemStats)
    and [`GCStats`](/pkg/runtime/#GCStats) structs.
    This array is a circular buffer of times when garbage collection pauses ended.
    The corresponding pause durations are already recorded in
    [`PauseNs`](/pkg/runtime/#MemStats.PauseNs)
  - The [`runtime/race`](/pkg/runtime/race/) package
    now supports FreeBSD, which means the
    [`go`](/pkg/cmd/go/) command's `-race`
    flag now works on FreeBSD.
  - The [`sync/atomic`](/pkg/sync/atomic/) package
    has a new type, [`Value`](/pkg/sync/atomic/#Value).
    `Value` provides an efficient mechanism for atomic loads and
    stores of values of arbitrary type.
  - In the [`syscall`](/pkg/syscall/) package's
    implementation on Linux, the
    [`Setuid`](/pkg/syscall/#Setuid)
    and [`Setgid`](/pkg/syscall/#Setgid) have been disabled
    because those system calls operate on the calling thread, not the whole process, which is
    different from other platforms and not the expected result.
  - The [`testing`](/pkg/testing/) package
    has a new facility to provide more control over running a set of tests.
    If the test code contains a function

```go
    func TestMain(m *testing.M)

```

    that function will be called instead of running the tests directly.
    The `M` struct contains methods to access and run the tests.
  - Also in the [`testing`](/pkg/testing/) package,
    a new [`Coverage`](/pkg/testing/#Coverage)
    function reports the current test coverage fraction,
    enabling individual tests to report how much they are contributing to the
    overall coverage.
  - The [`text/scanner`](/pkg/text/scanner/) package's
    [`Scanner`](/pkg/text/scanner/#Scanner) type
    has a new function,
    [`IsIdentRune`](/pkg/text/scanner/#Scanner.IsIdentRune),
    allowing one to control the definition of an identifier when scanning.
  - The [`text/template`](/pkg/text/template/) package's boolean
    functions `eq`, `lt`, and so on have been generalized to allow comparison
    of signed and unsigned integers, simplifying their use in practice.
    (Previously one could only compare values of the same signedness.)
    All negative values compare less than all unsigned values.
  - The `time` package now uses the standard symbol for the micro prefix,
    the micro symbol (U+00B5 'µ'), to print microsecond durations.
    [`ParseDuration`](/pkg/time/#ParseDuration) still accepts `us`
    but the package no longer prints microseconds as `us`.
    \
    _Updating_: Code that depends on the output format of durations
    but does not use ParseDuration will need to be updated.

---
Source: The Go project, https://go.dev/doc/go1.4. Licence: BSD 3-Clause, text CC BY 4.0.
