# DRAFT RELEASE NOTES: Standard library

### SIMD

Go now includes support for hardware-accelerated vector operations on
`GOARCH=amd64`, `GOARCH=arm64`, `GOARCH=wasm`, and `GOARCH=wasm32`, as well as
emulated support on all platforms. Vector operations—also known as SIMD or
Single Instruction, Multiple Data—can dramatically improve performance when
operating on large amounts of data, from numerical computations to Go's own
garbage collector.

Two new packages provide access to SIMD operations: [`simd`](/pkg/simd) and
[`simd/archsimd`](/pkg/simd/archsimd). The `simd` package provides an API that
is completely portable across architectures, old and new CPU models, and even
different hardware vector sizes. It uses function multi-compilation, so a
single binary can run across a range of CPU models while automatically taking
advantage of the best SIMD capabilities and optimizations, as well as the widest
supported vectors, detected at run time.

The `simd/archsimd` package provides architecture-specific APIs that differ
between platforms, akin to how the [`syscall`](/pkg/syscall) package differs
between operating systems. The `archsimd` API is broader than the `simd` API
but also exposes more of the per-architecture complexities of SIMD code, such as
CPU feature checks.

The two packages work together, and you can fluidly move data between them, so
you get the best of both worlds: you can write portable SIMD code and dip into
architecture-specific operations when you need a boost from a particular unusual
instruction.

These packages and their compiler support can be disabled by setting
`GOEXPERIMENT=nosimdstable` at build time. This setting is expected to be
removed in a future release.

Additional experimental APIs, including arm64 SVE support and more coverage of
amd64 AVX operations, are available by setting `GOEXPERIMENT=simd` at build
time. These APIs are not subject to the
[Go 1 compatibility promise](/doc/go1compat).

### TLS certificate revocation checking with UPKI

[`crypto/tls`](/pkg/crypto/tls/) clients now check end-entity server certificates
against a local [UPKI revocation cache](https://c2sp.org/upki-revocation).
If the cache reports a certificate as revoked, the handshake fails with a
[`CertificateVerificationError`](/pkg/crypto/tls#CertificateVerificationError)
wrapping [`ErrUPKIRevoked`](/pkg/crypto/tls#ErrUPKIRevoked).

Programs targeting Go 1.28 or later automatically look for a
[user cache and then a system cache](/pkg/crypto/tls#UPKIRevocationConfig.Directory).
A system component such as [rustls/upki](https://github.com/rustls/upki) is
necessary to populate and maintain this cache. This may be provided by your
operating system, or installed as a user. The [`GODEBUG` setting](/doc/godebug)
`tlsupki=0` disables automatic discovery. Programs targeting Go 1.27 or earlier
can opt in with `tlsupki=1`.

By default, verification proceeds if no cache is found, if the cache has no
information about the certificate, or if the certificate has no embedded
Signed Certificate Timestamps (SCTs). The new
[`Config.UPKIRevocation`](/pkg/crypto/tls#Config.UPKIRevocation)
field lets applications configure an explicit cache directory, change how
inconclusive checks are handled, or disable checking entirely.

### New go/analysis package

The API of the Go analysis framework, first published in 2019 at
[`golang.org/x/tools/go/analysis`](https://pkg.go.dev/golang.org/x/tools/go/analysis) as part of the Go 1.12 reorganization
of `cmd/vet`, is now part of the standard library.
The new [`go/analysis`](/pkg/go/analysis) package declares the types, such as [`Analyzer`](/pkg/go/analysis#Analyzer),
[`Pass`](/pkg/go/analysis#Pass), and [`Diagnostic`](/pkg/go/analysis#Diagnostic), that define the interface between analysis
drivers (such as `cmd/vet`, `gopls`, and `staticcheck`), and specific
analyzers (sometimes called checks or linters).
Aside from the package path, the actual API is identical.

Publishing these interfaces in the standard library is a necessary
step towards [running workspace-defined vet checks in `go test`](#vetfiles),
described above.

### New go/types/exportdata package

The new [`go/types/exportdata`](/pkg/go/types/exportdata) package provides a codec for type
export data. [`Encode`](/pkg/go/types/exportdata#Encode) returns an encoding of a [`go/types.Package`](/pkg/go/types#Package),
and [`Decode`](/pkg/go/types/exportdata#Decode) reconstructs the package from that encoding, allowing
tools to save and reload type information without type-checking
from source. The encoding may be "deep", describing all objects
reachable from the package's API, or "shallow", describing only the
package's own objects.
This package may be used to decode the files produced by `go list -export`.

See the [Type export data](#exportdata) section for an overview.

### Minor changes to the library

#### [`crypto/ecdsa`](/pkg/crypto/ecdsa/)

[`SignASN1`](/pkg/crypto/ecdsa#SignASN1), [`Sign`](/pkg/crypto/ecdsa#Sign), and [`PrivateKey.Sign`](/pkg/crypto/ecdsa#PrivateKey.Sign) now return an error, and [`VerifyASN1`](/pkg/crypto/ecdsa#VerifyASN1)
and [`Verify`](/pkg/crypto/ecdsa#Verify) now return false, if the hash is shorter than 16 bytes or longer
than 64 bytes. Such inputs are not the output of a supported hash function, and
suggest a message is being passed instead of its hash, which can be severely
insecure.

#### [`crypto/tls`](/pkg/crypto/tls/)

The `signature_algorithms_cert` extension is no longer sent, because some
middleboxes reject it when it includes ML-DSA. As a result, support for SHA-1
signatures in certificates is no longer advertised by default. The extension
can be re-enabled, without ML-DSA, with the `tlssigalgscert=1` `GODEBUG` option.

#### [`crypto/x509`](/pkg/crypto/x509/)

[`ParseCertificate`](/pkg/crypto/x509#ParseCertificate), [`ParseCertificateRequest`](/pkg/crypto/x509#ParseCertificateRequest), [`ParseRevocationList`](/pkg/crypto/x509#ParseRevocationList) and
[`ParsePKIXPublicKey`](/pkg/crypto/x509#ParsePKIXPublicKey) now reject trailing data after the parameters of an
AlgorithmIdentifier, after the RSAPublicKey structure of an RSA public key
and after its public exponent, and after the named curve of an ECDSA public key.

[`ParseECPrivateKey`](/pkg/crypto/x509#ParseECPrivateKey) now rejects trailing data after the ECPrivateKey
structure, matching [`ParsePKCS1PrivateKey`](/pkg/crypto/x509#ParsePKCS1PrivateKey). This also applies to EC keys
embedded in PKCS #8 and parsed with [`ParsePKCS8PrivateKey`](/pkg/crypto/x509#ParsePKCS8PrivateKey).

[`ParseCertificate`](/pkg/crypto/x509#ParseCertificate) and [`ParseCertificateRequest`](/pkg/crypto/x509#ParseCertificateRequest) now reject trailing data
after the value of the key usage, basic constraints, subject alternative
name, extended key usage and certificate policies extensions.

Signature algorithm parameters other than NULL or absent for RSA PKCS #1 v1.5
and ECDSA are no longer accepted in certificates, certificate requests, and
revocation lists.

#### [`debug/macho`](/pkg/debug/macho/)

If a Mach-O file does not contain DWARF sections, [`File.DWARF`](/pkg/debug/macho#File.DWARF) now loads
the debug information from the associated split DWARF file in
`.dSYM/Contents/Resources/DWARF/` if available.

#### [`debug/pe`](/pkg/debug/pe/)

The [`ImportDirectory`](/pkg/debug/pe#ImportDirectory) type is now marked as deprecated.
It was exported by accident, is an internal detail of the package,
and should not be used directly.

#### [`embed`](/pkg/embed/)

The `ReadAt` methods of files returned by [`embed.FS`](/pkg/embed#FS) now return
[`io.EOF`](/pkg/io#EOF) when called with an offset at or beyond the end of the
file, as required by [`io.ReaderAt`](/pkg/io#ReaderAt).

#### [`encoding/base32`](/pkg/encoding/base32/)

[`Encoding.EncodedLen`](/pkg/encoding/base32#Encoding.EncodedLen) now panics if the encoded length overflows `int`,
rather than returning a negative number.

#### [`encoding/base64`](/pkg/encoding/base64/)

[`Encoding.EncodedLen`](/pkg/encoding/base64#Encoding.EncodedLen) now panics if the encoded length overflows `int`,
rather than returning a negative number.

#### [`flag`](/pkg/flag/)

The new [`FlagSet.All`](/pkg/flag#FlagSet.All) method returns an iterator over all the flags in the `FlagSet`;
the function [`All`](/pkg/flag#All) does the same for the global [`CommandLine`](/pkg/flag#CommandLine) flag set.
The new [`Flag.IsSet`](/pkg/flag#Flag.IsSet) field indicates whether the flag has been set.

#### [`go/build`](/pkg/go/build/)

The [`ArchChar`](/pkg/go/build#ArchChar) function is deprecated, as it no longer varies by architecture.

#### [`go/doc`](/pkg/go/doc/)

The new [`Deprecated`](/pkg/go/doc#Deprecated) function reports the deprecation notice in a doc comment, if any.

#### [`go/doc/comment`](/pkg/go/doc/comment/)

Doc comment parsing no longer rewrites ASCII quote sequences (`''`, ``` `` ```)
into Unicode smart quotes.

#### [`go/format`](/pkg/go/format/)

Formatting Go source code no longer rewrites ASCII quote sequences (`''`,
```

#### [`go/parser`](/pkg/go/parser/)

The [`ResolveFile`](/pkg/go/parser#ResolveFile) function performs legacy syntactic identifier
resolution on an [`ast.File`](/pkg/go/ast#File) syntax tree. This resolution is
deprecated; new applications should instead use [`go/types`](/pkg/go/types).
This function is provided to ease the transition away from the old
resolution in applications that mostly parse files in
[`SkipObjectResolution`](/pkg/go/parser#SkipObjectResolution) mode but later encounter some cases where the
old resolution is needed.

#### [`go/types`](/pkg/go/types/)

The new [`CommonUnderlying`](/pkg/go/types#CommonUnderlying) function returns the common underlying type
(if any) of the types in a type set. If its argument is a type
parameter, the result is the single underlying type (if it exists) of
all types in its constraint's type set; otherwise, the result is the
type's underlying type. (This is equivalent to the "core type" concept
formerly used in the Go specification.)

The new [`StrictlyComparable`](/pkg/go/types#StrictlyComparable) function reports whether values of a given type are [strictly comparable](/ref/spec#Comparison_operators).

The new [`NewTypeList`](/pkg/go/types#NewTypeList) and [`NewTypeParamList`](/pkg/go/types#NewTypeParamList) functions
create [`TypeList`](/pkg/go/types#TypeList) and [`TypeParamList`](/pkg/go/types#TypeParamList) instances
from slices of their respective element types.

The new [`Scope.Objects`](/pkg/go/types#Scope.Objects) method returns the sequence of [`Object`](/pkg/go/types#Object)s in the [`Scope`](/pkg/go/types#Scope).

#### [`log/slog`](/pkg/log/slog/)

Previously, direct calls to [`Handler.WithGroup`](/pkg/log/slog#Handler.WithGroup) that passed `""`, including
those inside [`MultiHandler`](/pkg/log/slog#MultiHandler), would erroneously insert a group with name `""`
instead of doing nothing. This bug is now fixed.

#### [`maps`](/pkg/maps/)

The new [`Grow`](/pkg/maps#Grow) function increases the capacity of an existing map
so that a known number of additional entries can be added without
repeated incremental growth, for example before a [`Copy`](/pkg/maps#Copy) into a map
that cannot be replaced.

#### [`math`](/pkg/math/)

The new [`FMA32`](/pkg/math#FMA32) function computes `x*y + z` for `float32` values with only one
rounding. It uses a hardware fused multiply-add instruction where available.

#### [`mime/multipart`](/pkg/mime/multipart/)

The new [`Reader.ReadFormWithLimits`](/pkg/mime/multipart#Reader.ReadFormWithLimits)
method permits specifying additional limits on the memory and disk usage of parsed forms.

#### [`net`](/pkg/net/)

The [`IPMask`](/pkg/net#IPMask), and [`HardwareAddr`](/pkg/net#HardwareAddr) types each now implement
a [`encoding.TextUnmarshaler`](/pkg/encoding#TextUnmarshaler) method. This method will recognize
the current marshaling of those types, as well as a planned future
marshaling format. The future marshaling format will be readable
in JSON format, unlike the current format which is a base64 encoding.
The future marshaling format will become the default in Go 1.30.
This is being done as a two-step process so that JSON generated
by this release of Go can still be read by earlier releases of Go.

The unused [`DNSConfigError`](/pkg/net#DNSConfigError) type is deprecated.

#### [`net/http`](/pkg/net/http/)

The new [`HTTP2Config.EnableConnectProtocol`](/pkg/net/http#HTTP2Config.EnableConnectProtocol) field enables support for the
Extended CONNECT protocol defined in [RFC 8441](https://www.rfc-editor.org/rfc/rfc8441).
When enabled, HTTP/2 servers advertise support for Extended CONNECT requests.

The new method [`Server.HandleRequest`](/pkg/net/http#Server.HandleRequest) handles a request as if it was received by the server.

The long-deprecated [`Transport.CancelRequest`](/pkg/net/http#Transport.CancelRequest) now does nothing.
Use [`NewRequestWithContext`](/pkg/net/http#NewRequestWithContext) (available since Go 1.13)
to create a cancellable request.
The previous behavior can be restored with the `httptransportcancelrequest=1` `GODEBUG` setting.

[`ProxyFromEnvironment`](/pkg/net/http#ProxyFromEnvironment) now prioritizes lowercase proxy environment variables
(`http_proxy`, `https_proxy`, and `no_proxy`) over the uppercase versions if
both are set to different values. This change also affects default proxy lookups
in [`DefaultTransport`](/pkg/net/http#DefaultTransport) and [`DefaultClient`](/pkg/net/http#DefaultClient) by extension.

The new [`MethodQuery`](/pkg/net/http#MethodQuery) constant represents the HTTP QUERY method defined in
[RFC 10008](https://www.rfc-editor.org/rfc/rfc10008).

The HTTP/2 server now lets a connection's serve goroutine exit while
the connection has nothing to do, restarting it on demand. This
reduces memory usage for servers with many idle connections or many
handlers idling mid-response (such as long polls).

[`Server`](/pkg/net/http#Server) now permits setting limits on the size of parsed data.
These limits apply to all [`Request`](/pkg/net/http#Request)s originating from the server.

  - [`Server.QueryLimits`](/pkg/net/http#Server.QueryLimits) limits URL query parameters.
  - [`Server.PostFormLimits`](/pkg/net/http#Server.PostFormLimits) limits `application/x-www-form-urlencoded` forms (post forms).
  - [`Server.MultipartFormLimits`](/pkg/net/http#Server.MultipartFormLimits) limits `multipart/form-data` forms (multipart forms).

The existing [`Request.ParseForm`](/pkg/net/http#Request.ParseForm) and
[`Request.FormValue`](/pkg/net/http#Request.FormValue) methods
blend URL query parameters, post form values, and multipart forms.
[`Request`](/pkg/net/http#Request) now provides ways to parse and access
URL query parameters and form data distinctly:

  - The new [`Request.Query`](/pkg/net/http#Request.Query) field contains URL query parameters,
    and the existing [`Request.PostForm`](/pkg/net/http#Request.PostForm) field contains form values.
  - The new [`Request.QueryValue`](/pkg/net/http#Request.QueryValue) method returns a named URL query parameter,
    and the existing [`Request.PostFormValue`](/pkg/net/http#Request.PostFormValue) method returns a named form value.
  - The new [`Request.ParseQuery`](/pkg/net/http#Request.ParseQuery) method parses URL query parameters.
  - The new [`Request.ParsePostForm`](/pkg/net/http#Request.ParsePostForm) method parses form values.

The new [`Server.DisableImplicitMultipartForm`](/pkg/net/http#Server.DisableImplicitMultipartForm)
field permits clearly distinguishing between post forms and multipart forms.
When set, [`Request`](/pkg/net/http#Request)s originating from a server will only parse
multipart forms in methods which explicitly operate on multipart forms.
In particular, [`Request.FormValue`](/pkg/net/http#Request.FormValue) and
[`Request.PostFormValue`](/pkg/net/http#Request.PostFormValue) will not parse multipart forms,
and multipart form parsing will not populate [`Request.PostForm`](/pkg/net/http#Request.PostForm).

In addition, new [`Request`](/pkg/net/http#Request) methods permit limiting the size of parsed data
(superseding the server limits when present):

  - [`Request.ParseQueryWithLimits`](/pkg/net/http#Request.ParseQueryWithLimits)
  - [`Request.ParsePostFormWithLimits`](/pkg/net/http#Request.ParsePostFormWithLimits)
  - [`Request.ParseMultipartFormWithLimits`](/pkg/net/http#Request.ParseMultipartFormWithLimits)

[`Transport`](/pkg/net/http#Transport) uses an entirely rewritten connection pool,
which manages HTTP/1 and HTTP/2 connections in a single pool.

Transport connection limits now consistently apply to all connections:
[`Transport.MaxIdleConns`](/pkg/net/http#Transport.MaxIdleConns), [`Transport.MaxIdleConnsPerHost`](/pkg/net/http#Transport.MaxIdleConnsPerHost), and [`Transport.MaxConnsPerHost`](/pkg/net/http#Transport.MaxConnsPerHost)
all apply to the combined total of HTTP/1 and HTTP/2 connections.
Previously, these limits were applied inconsistently or not at all to HTTP/2 connections.

Concurrent requests to the same host now coalesce onto a single dial
when HTTP/2 is enabled. If HTTP/2 is negotiated, the requests will share
the new connection.

#### [`net/url`](/pkg/net/url/)

The new [`MustParse`](/pkg/net/url#MustParse) function returns the parsed [`URL`](/pkg/net/url#URL)
or panics on error.
It can simplify some common uses of [`Parse`](/pkg/net/url#Parse).
For instance, initializing variables with valid URL string constants.

The new [`ParseQueryWithLimits`](/pkg/net/url#ParseQueryWithLimits) function permits
specifying a limit on the number of parsed query values.

#### [`reflect`](/pkg/reflect/)

[`Value.Interface`](/pkg/reflect#Value.Interface),
[`TypeAssert`](/pkg/reflect#TypeAssert),
and [`Value.Convert`](/pkg/reflect#Value.Convert) now panic for a
type that contains [`runtime/cgo.Incomplete`](/pkg/runtime/cgo#Incomplete),
such as a C struct type that is declared but not defined,
and [`Value.CanInterface`](/pkg/reflect#Value.CanInterface) and
[`Value.CanConvert`](/pkg/reflect#Value.CanConvert) report false.
Go does not necessarily have complete size or layout information for these types,
so values of them must not be allocated or copied by Go,
and each of these operations makes a copy.
For the same reason, [`Value.Call`](/pkg/reflect#Value.Call) and
[`MakeFunc`](/pkg/reflect#MakeFunc) panic for a function
type with a parameter or result of such a type.
In-place operations, such as [`Value.Set`](/pkg/reflect#Value.Set),
[`Value.SetZero`](/pkg/reflect#Value.SetZero),
[`Value.Field`](/pkg/reflect#Value.Field),
and [`Value.Addr`](/pkg/reflect#Value.Addr),
are unchanged, as are [`Zero`](/pkg/reflect#Zero) and all
operations on pointers to such values.

[`Type.CanSeq`](/pkg/reflect#Type.CanSeq) now reports false for send-only channel types, since
[`Value.Seq`](/pkg/reflect#Value.Seq) panics when it tries to receive from such a channel.

#### [`regexp`](/pkg/regexp/)

New [`Regexp.All`](/pkg/regexp#Regexp.All), [`Regexp.AllIndex`](/pkg/regexp#Regexp.AllIndex), [`Regexp.AllString`](/pkg/regexp#Regexp.AllString), [`Regexp.AllStringIndex`](/pkg/regexp#Regexp.AllStringIndex),
[`Regexp.AllStringSubmatch`](/pkg/regexp#Regexp.AllStringSubmatch), [`Regexp.AllStringSubmatchIndex`](/pkg/regexp#Regexp.AllStringSubmatchIndex), [`Regexp.AllSubmatch`](/pkg/regexp#Regexp.AllSubmatch), and
[`Regexp.AllSubmatchIndex`](/pkg/regexp#Regexp.AllSubmatchIndex) iterator methods on [`Regexp`](/pkg/regexp#Regexp) allow incremental matching of the input.

The new [`Regexp.SplitSeq`](/pkg/regexp#Regexp.SplitSeq) method iterates over the results of splitting the input with the
regular expression.

#### [`runtime/secret`](/pkg/runtime/secret/)

The experimental [`runtime/secret`](/pkg/runtime/secret) package (enabled with
`GOEXPERIMENT=runtimesecret`) now supports `linux/loong64`.

#### [`strconv`](/pkg/strconv/)

When [`Unquote`](/pkg/strconv#Unquote) is applied to a string containing a single-quoted rune
literal, it now correctly returns the rune's UTF-8 encoding, even when
the literal uses a hexadecimal or octal escape, as in
``Unquote(`'\xff'`)``. (Previously it would return a string whose
sole byte had the same numeric value as the rune, which is incorrect
for non-ASCII.)

#### [`sync`](/pkg/sync/)

The new [`Counter`](/pkg/sync#Counter) type is a sharded counter of `int64`, `uint64`, or `float64`
values that is optimized for frequent concurrent updates ([`Add`](/pkg/sync#Counter.Add))
and infrequent reads ([`Value`](/pkg/sync#Counter.Value)).
Updates are spread across per-processor shards, so `Add` remains fast even when many goroutines update the same counter,
while `Value` sums the shards and takes time proportional to `GOMAXPROCS`.
The zero value of a `Counter` is ready to use.

#### [`syscall`](/pkg/syscall/)

On Linux, [`SysProcAttr`](/pkg/syscall#SysProcAttr) has new fields to support enforcement of Landlock policies
(`UseLandlock`, `LandlockFD`, and `LandlockFlags`) and the `PR_SET_NO_NEW_PRIVS` flag
for newly spawned subprocesses.

On Windows, [`SysProcAttr`](/pkg/syscall#SysProcAttr) has several new fields to support additional process
creation features: `Jobs` (`[]Handle`) specifies a list of job object handles
to associate with the new process, `Console` (`Handle`) specifies a console
handle to connect to the process, `Desktop` (`string`) specifies the name of
the desktop on which the process will start, and `AppContainer`
(`*AppContainer`) specifies a pointer to a new [`AppContainer`](/pkg/syscall#AppContainer) struct to create
the process within an AppContainer using the provided SID and capabilities.

#### [`testing/fstest`](/pkg/testing/fstest/)

The `ReadAt` methods of files returned by [`testing/fstest.MapFS.Open`](/pkg/testing/fstest#MapFS.Open)
now return [`io.EOF`](/pkg/io#EOF) when called with an offset at or beyond the end
of the file, as required by [`io.ReaderAt`](/pkg/io#ReaderAt).

#### [`testing/synctest`](/pkg/testing/synctest/)

The new [`Subtest`](/pkg/testing/synctest#Subtest) convenience function combines [`testing.T.Run`](/pkg/testing#T.Run) and [`testing/synctest.Test`](/pkg/testing/synctest#Test).

#### [`time`](/pkg/time/)

[`Parse`](/pkg/time#Parse) and [`ParseInLocation`](/pkg/time#ParseInLocation) now accept a numeric time zone abbreviation
with minutes, such as `"+0530"`, where the layout has a zone abbreviation
(`MST`). A numeric abbreviation that the location does not define now gets
the offset it denotes rather than a zero offset. Numeric abbreviations
with three or more than four digits are no longer accepted.

On Windows, the monotonic clock used by [`Now`](/pkg/time#Now) now has a resolution of
100 nanoseconds. Previously, its resolution was on the order of milliseconds.
This improves the precision of elapsed-time measurements, such as those
made with [`Since`](/pkg/time#Since).

## Ports

### AIX

The aix/ppc64 port (`GOOS=aix GOARCH=ppc64`) has been marked [broken](/wiki/PortingPolicy#broken-ports).
See [issue 83648](/issue/83648) for details.

### Darwin

Go 1.28 is the last release that will run on macOS 13 Ventura. Go 1.29 will require macOS 14 Sonoma or later.

### OpenBSD

The `openbsd/amd64` port now supports the PIE build mode (`-buildmode=pie`).

### WebAssembly

A fully 32-bit implementation of the WebAssembly port has been added under `GOARCH=wasm32` on `GOOS=wasip1`. This is similar to `GOARCH=wasm`, except that pointers and `int` are 32-bit, providing better interoperability with the host.
Compared to `GOARCH=wasm`, this port is expected to use a smaller amount of the linear memory.

For `GOARCH=wasm`, the `GOWASM` environment variable now accepts a new
value, `stackswitch`.
When the `GOWASM=stackswitch` feature flag is set at build time, the runtime
uses experimental WebAssembly
[stack switching](https://github.com/WebAssembly/stack-switching)
continuations to switch goroutines instead of unwinding and rewinding the
WebAssembly stack.
This allows the compiler to generate structured control flow, resulting in some initial general performance optimizations.
Binaries are about 7% smaller and most code runs faster.

See the [WebAssembly wiki page](/wiki/WebAssembly) for supported engines,
versions, platforms, and flags.
See [issue 81963](/issue/81963) for details and to provide feedback.

Special thanks to Ezra Cooper at the University of Edinburgh for
contributing to the design and implementation of this work.

---
Source: The Go project, https://go.dev/doc/go1.28. Licence: BSD 3-Clause, text CC BY 4.0.
