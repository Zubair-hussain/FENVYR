# Introduction to Go 1.5: Standard library

### Flag

The flag package's
[`PrintDefaults`](/pkg/flag/#PrintDefaults)
function, and method on [`FlagSet`](/pkg/flag/#FlagSet),
have been modified to create nicer usage messages.
The format has been changed to be more human-friendly and in the usage
messages a word quoted with \`backquotes\` is taken to be the name of the
flag's operand to display in the usage message.
For instance, a flag created with the invocation,

	cpuFlag = flag.Int("cpu", 1, "run `N` processes in parallel")

will show the help message,

	-cpu N
	    	run N processes in parallel (default 1)

Also, the default is now listed only when it is not the zero value for the type.

### Floats in math/big

The [`math/big`](/pkg/math/big/) package
has a new, fundamental data type,
[`Float`](/pkg/math/big/#Float),
which implements arbitrary-precision floating-point numbers.
A `Float` value is represented by a boolean sign,
a variable-length mantissa, and a 32-bit fixed-size signed exponent.
The precision of a `Float` (the mantissa size in bits)
can be specified explicitly or is otherwise determined by the first
operation that creates the value.
Once created, the size of a `Float`'s mantissa may be modified with the
[`SetPrec`](/pkg/math/big/#Float.SetPrec) method.
`Floats` support the concept of infinities, such as are created by
overflow, but values that would lead to the equivalent of IEEE 754 NaNs
trigger a panic.
`Float` operations support all IEEE-754 rounding modes.
When the precision is set to 24 (53) bits,
operations that stay within the range of normalized `float32`
(`float64`)
values produce the same results as the corresponding IEEE-754
arithmetic on those values.

### Go types

The [`go/types`](/pkg/go/types/) package
up to now has been maintained in the `golang.org/x`
repository; as of Go 1.5 it has been relocated to the main repository.
The code at the old location is now deprecated.
There is also a modest API change in the package, discussed below.

Associated with this move, the
[`go/constant`](/pkg/go/constant/)
package also moved to the main repository;
it was `golang.org/x/tools/exact` before.
The [`go/importer`](/pkg/go/importer/) package
also moved to the main repository,
as well as some tools described above.

### Net

The DNS resolver in the net package has almost always used `cgo` to access
the system interface.
A change in Go 1.5 means that on most Unix systems DNS resolution
will no longer require `cgo`, which simplifies execution
on those platforms.
Now, if the system's networking configuration permits, the native Go resolver
will suffice.
The important effect of this change is that each DNS resolution occupies a goroutine
rather than a thread,
so a program with multiple outstanding DNS requests will consume fewer operating
system resources.

The decision of how to run the resolver applies at run time, not build time.
The `netgo` build tag that has been used to enforce the use
of the Go resolver is no longer necessary, although it still works.
A new `netcgo` build tag forces the use of the `cgo` resolver at
build time.
To force `cgo` resolution at run time set
`GODEBUG=netdns=cgo` in the environment.
More debug options are documented [here](/cl/11584).

This change applies to Unix systems only.
Windows, Mac OS X, and Plan 9 systems behave as before.

### Reflect

The [`reflect`](/pkg/reflect/) package
has two new functions: [`ArrayOf`](/pkg/reflect/#ArrayOf)
and [`FuncOf`](/pkg/reflect/#FuncOf).
These functions, analogous to the extant
[`SliceOf`](/pkg/reflect/#SliceOf) function,
create new types at runtime to describe arrays and functions.

### Hardening

Several dozen bugs were found in the standard library
through randomized testing with the
[`go-fuzz`](https://github.com/dvyukov/go-fuzz) tool.
Bugs were fixed in the
[`archive/tar`](/pkg/archive/tar/),
[`archive/zip`](/pkg/archive/zip/),
[`compress/flate`](/pkg/compress/flate/),
[`encoding/gob`](/pkg/encoding/gob/),
[`fmt`](/pkg/fmt/),
[`html/template`](/pkg/html/template/),
[`image/gif`](/pkg/image/gif/),
[`image/jpeg`](/pkg/image/jpeg/),
[`image/png`](/pkg/image/png/), and
[`text/template`](/pkg/text/template/),
packages.
The fixes harden the implementation against incorrect and malicious inputs.

### Minor changes to the library

  - The [`archive/zip`](/pkg/archive/zip/) package's
    [`Writer`](/pkg/archive/zip/#Writer) type now has a
    [`SetOffset`](/pkg/archive/zip/#Writer.SetOffset)
    method to specify the location within the output stream at which to write the archive.
  - The [`Reader`](/pkg/bufio/#Reader) in the
    [`bufio`](/pkg/bufio/) package now has a
    [`Discard`](/pkg/bufio/#Reader.Discard)
    method to discard data from the input.
  - In the [`bytes`](/pkg/bytes/) package,
    the [`Buffer`](/pkg/bytes/#Buffer) type
    now has a [`Cap`](/pkg/bytes/#Buffer.Cap) method
    that reports the number of bytes allocated within the buffer.
    Similarly, in both the [`bytes`](/pkg/bytes/)
    and [`strings`](/pkg/strings/) packages,
    the [`Reader`](/pkg/bytes/#Reader)
    type now has a [`Size`](/pkg/bytes/#Reader.Size)
    method that reports the original length of the underlying slice or string.
  - Both the [`bytes`](/pkg/bytes/) and
    [`strings`](/pkg/strings/) packages
    also now have a [`LastIndexByte`](/pkg/bytes/#LastIndexByte)
    function that locates the rightmost byte with that value in the argument.
  - The [`crypto`](/pkg/crypto/) package
    has a new interface, [`Decrypter`](/pkg/crypto/#Decrypter),
    that abstracts the behavior of a private key used in asymmetric decryption.
  - In the [`crypto/cipher`](/pkg/crypto/cipher/) package,
    the documentation for the [`Stream`](/pkg/crypto/cipher/#Stream)
    interface has been clarified regarding the behavior when the source and destination are
    different lengths.
    If the destination is shorter than the source, the method will panic.
    This is not a change in the implementation, only the documentation.
  - Also in the [`crypto/cipher`](/pkg/crypto/cipher/) package,
    there is now support for nonce lengths other than 96 bytes in AES's Galois/Counter mode (GCM),
    which some protocols require.
  - In the [`crypto/elliptic`](/pkg/crypto/elliptic/) package,
    there is now a `Name` field in the
    [`CurveParams`](/pkg/crypto/elliptic/#CurveParams) struct,
    and the curves implemented in the package have been given names.
    These names provide a safer way to select a curve, as opposed to
    selecting its bit size, for cryptographic systems that are curve-dependent.
  - Also in the [`crypto/elliptic`](/pkg/crypto/elliptic/) package,
    the [`Unmarshal`](/pkg/crypto/elliptic/#Unmarshal) function
    now verifies that the point is actually on the curve.
    (If it is not, the function returns nils).
    This change guards against certain attacks.
  - The [`crypto/sha512`](/pkg/crypto/sha512/)
    package now has support for the two truncated versions of
    the SHA-512 hash algorithm, SHA-512/224 and SHA-512/256.
  - The [`crypto/tls`](/pkg/crypto/tls/) package
    minimum protocol version now defaults to TLS 1.0.
    The old default, SSLv3, is still available through [`Config`](/pkg/crypto/tls/#Config) if needed.
  - The [`crypto/tls`](/pkg/crypto/tls/) package
    now supports Signed Certificate Timestamps (SCTs) as specified in RFC 6962.
    The server serves them if they are listed in the
    [`Certificate`](/pkg/crypto/tls/#Certificate) struct,
    and the client requests them and exposes them, if present,
    in its [`ConnectionState`](/pkg/crypto/tls/#ConnectionState) struct.
  - The stapled OCSP response to a [`crypto/tls`](/pkg/crypto/tls/) client connection,
    previously only available via the
    [`OCSPResponse`](/pkg/crypto/tls/#Conn.OCSPResponse) method,
    is now exposed in the [`ConnectionState`](/pkg/crypto/tls/#ConnectionState) struct.
  - The [`crypto/tls`](/pkg/crypto/tls/) server implementation
    will now always call the
    `GetCertificate` function in
    the [`Config`](/pkg/crypto/tls/#Config) struct
    to select a certificate for the connection when none is supplied.
  - Finally, the session ticket keys in the
    [`crypto/tls`](/pkg/crypto/tls/) package
    can now be changed while the server is running.
    This is done through the new
    [`SetSessionTicketKeys`](/pkg/crypto/tls/#Config.SetSessionTicketKeys)
    method of the
    [`Config`](/pkg/crypto/tls/#Config) type.
  - In the [`crypto/x509`](/pkg/crypto/x509/) package,
    wildcards are now accepted only in the leftmost label as defined in
    [the specification](https://tools.ietf.org/html/rfc6125#section-6.4.3).
  - Also in the [`crypto/x509`](/pkg/crypto/x509/) package,
    the handling of unknown critical extensions has been changed.
    They used to cause parse errors but now they are parsed and caused errors only
    in [`Verify`](/pkg/crypto/x509/#Certificate.Verify).
    The new field `UnhandledCriticalExtensions` of
    [`Certificate`](/pkg/crypto/x509/#Certificate) records these extensions.
  - The [`DB`](/pkg/database/sql/#DB) type of the
    [`database/sql`](/pkg/database/sql/) package
    now has a [`Stats`](/pkg/database/sql/#DB.Stats) method
    to retrieve database statistics.
  - The [`debug/dwarf`](/pkg/debug/dwarf/)
    package has extensive additions to better support DWARF version 4.
    See for example the definition of the new type
    [`Class`](/pkg/debug/dwarf/#Class).
  - The [`debug/dwarf`](/pkg/debug/dwarf/) package
    also now supports decoding of DWARF line tables.
  - The [`debug/elf`](/pkg/debug/elf/)
    package now has support for the 64-bit PowerPC architecture.
  - The [`encoding/base64`](/pkg/encoding/base64/) package
    now supports unpadded encodings through two new encoding variables,
    [`RawStdEncoding`](/pkg/encoding/base64/#RawStdEncoding) and
    [`RawURLEncoding`](/pkg/encoding/base64/#RawURLEncoding).
  - The [`encoding/json`](/pkg/encoding/json/) package
    now returns an [`UnmarshalTypeError`](/pkg/encoding/json/#UnmarshalTypeError)
    if a JSON value is not appropriate for the target variable or component
    to which it is being unmarshaled.
  - The `encoding/json`'s
    [`Decoder`](/pkg/encoding/json/#Decoder)
    type has a new method that provides a streaming interface for decoding
    a JSON document:
    [`Token`](/pkg/encoding/json/#Decoder.Token).
    It also interoperates with the existing functionality of `Decode`,
    which will continue a decode operation already started with `Decoder.Token`.
  - The [`flag`](/pkg/flag/) package
    has a new function, [`UnquoteUsage`](/pkg/flag/#UnquoteUsage),
    to assist in the creation of usage messages using the new convention
    described above.
  - In the [`fmt`](/pkg/fmt/) package,
    a value of type [`Value`](/pkg/reflect/#Value) now
    prints what it holds, rather than use the `reflect.Value`'s `Stringer`
    method, which produces things like ``.
  - The [`EmptyStmt`](/pkg/ast/#EmptyStmt) type
    in the [`go/ast`](/pkg/go/ast/) package now
    has a boolean `Implicit` field that records whether the
    semicolon was implicitly added or was present in the source.
  - For forward compatibility the [`go/build`](/pkg/go/build/) package
    reserves `GOARCH` values for a number of architectures that Go might support one day.
    This is not a promise that it will.
    Also, the [`Package`](/pkg/go/build/#Package) struct
    now has a `PkgTargetRoot` field that stores the
    architecture-dependent root directory in which to install, if known.
  - The (newly migrated) [`go/types`](/pkg/go/types/)
    package allows one to control the prefix attached to package-level names using
    the new [`Qualifier`](/pkg/go/types/#Qualifier)
    function type as an argument to several functions. This is an API change for
    the package, but since it is new to the core, it is not breaking the Go 1 compatibility
    rules since code that uses the package must explicitly ask for it at its new location.
    To update, run
    [`go fix`](/cmd/go/#hdr-Run_go_tool_fix_on_packages) on your package.
  - In the [`image`](/pkg/image/) package,
    the [`Rectangle`](/pkg/image/#Rectangle) type
    now implements the [`Image`](/pkg/image/#Image) interface,
    so a `Rectangle` can serve as a mask when drawing.
  - Also in the [`image`](/pkg/image/) package,
    to assist in the handling of some JPEG images,
    there is now support for 4:1:1 and 4:1:0 YCbCr subsampling and basic
    CMYK support, represented by the new `image.CMYK` struct.
  - The [`image/color`](/pkg/image/color/) package
    adds basic CMYK support, through the new
    [`CMYK`](/pkg/image/color/#CMYK) struct,
    the [`CMYKModel`](/pkg/image/color/#CMYKModel) color model, and the
    [`CMYKToRGB`](/pkg/image/color/#CMYKToRGB) function, as
    needed by some JPEG images.
  - Also in the [`image/color`](/pkg/image/color/) package,
    the conversion of a [`YCbCr`](/pkg/image/color/#YCbCr)
    value to `RGBA` has become more precise.
    Previously, the low 8 bits were just an echo of the high 8 bits;
    now they contain more accurate information.
    Because of the echo property of the old code, the operation
    `uint8(r)` to extract an 8-bit red value worked, but is incorrect.
    In Go 1.5, that operation may yield a different value.
    The correct code is, and always was, to select the high 8 bits:
    `uint8(r>>8)`.
    Incidentally, the `image/draw` package
    provides better support for such conversions; see
    [this blog post](/blog/go-imagedraw-package)
    for more information.
  - Finally, as of Go 1.5 the closest match check in
    [`Index`](/pkg/image/color/#Palette.Index)
    now honors the alpha channel.
  - The [`image/gif`](/pkg/image/gif/) package
    includes a couple of generalizations.
    A multiple-frame GIF file can now have an overall bounds different
    from all the contained single frames' bounds.
    Also, the [`GIF`](/pkg/image/gif/#GIF) struct
    now has a `Disposal` field
    that specifies the disposal method for each frame.
  - The [`io`](/pkg/io/) package
    adds a [`CopyBuffer`](/pkg/io/#CopyBuffer) function
    that is like [`Copy`](/pkg/io/#Copy) but
    uses a caller-provided buffer, permitting control of allocation and buffer size.
  - The [`log`](/pkg/log/) package
    has a new [`LUTC`](/pkg/log/#LUTC) flag
    that causes time stamps to be printed in the UTC time zone.
    It also adds a [`SetOutput`](/pkg/log/#Logger.SetOutput) method
    for user-created loggers.
  - In Go 1.4, [`Max`](/pkg/math/#Max) was not detecting all possible NaN bit patterns.
    This is fixed in Go 1.5, so programs that use `math.Max` on data including NaNs may behave differently,
    but now correctly according to the IEEE754 definition of NaNs.
  - The [`math/big`](/pkg/math/big/) package
    adds a new [`Jacobi`](/pkg/math/big/#Jacobi)
    function for integers and a new
    [`ModSqrt`](/pkg/math/big/#Int.ModSqrt)
    method for the [`Int`](/pkg/math/big/#Int) type.
  - The mime package
    adds a new [`WordDecoder`](/pkg/mime/#WordDecoder) type
    to decode MIME headers containing RFC 204-encoded words.
    It also provides [`BEncoding`](/pkg/mime/#BEncoding) and
    [`QEncoding`](/pkg/mime/#QEncoding)
    as implementations of the encoding schemes of RFC 2045 and RFC 2047.
  - The [`mime`](/pkg/mime/) package also adds an
    [`ExtensionsByType`](/pkg/mime/#ExtensionsByType)
    function that returns the MIME extensions know to be associated with a given MIME type.
  - There is a new [`mime/quotedprintable`](/pkg/mime/quotedprintable/)
    package that implements the quoted-printable encoding defined by RFC 2045.
  - The [`net`](/pkg/net/) package will now
    [`Dial`](/pkg/net/#Dial) hostnames by trying each
    IP address in order until one succeeds.
    The `[Dialer](/pkg/net/#Dialer).DualStack`
    mode now implements Happy Eyeballs
    ([RFC 6555](https://tools.ietf.org/html/rfc6555)) by giving the
    first address family a 300ms head start; this value can be overridden by
    the new `Dialer.FallbackDelay`.
  - A number of inconsistencies in the types returned by errors in the
    [`net`](/pkg/net/) package have been
    tidied up.
    Most now return an
    [`OpError`](/pkg/net/#OpError) value
    with more information than before.
    Also, the [`OpError`](/pkg/net/#OpError)
    type now includes a `Source` field that holds the local
    network address.
  - The [`net/http`](/pkg/net/http/) package now
    has support for setting trailers from a server [`Handler`](/pkg/net/http/#Handler).
    For details, see the documentation for
    [`ResponseWriter`](/pkg/net/http/#ResponseWriter).
  - There is a new method to cancel a [`net/http`](/pkg/net/http/)
    `Request` by setting the new
    [`Request.Cancel`](/pkg/net/http/#Request)
    field.
    It is supported by `http.Transport`.
    The `Cancel` field's type is compatible with the
    [`context.Context.Done`](https://godoc.org/golang.org/x/net/context)
    return value.
  - Also in the [`net/http`](/pkg/net/http/) package,
    there is code to ignore the zero [`Time`](/pkg/time/#Time) value
    in the [`ServeContent`](/pkg/net/#ServeContent) function.
    As of Go 1.5, it now also ignores a time value equal to the Unix epoch.
  - The [`net/http/fcgi`](/pkg/net/http/fcgi/) package
    exports two new errors,
    [`ErrConnClosed`](/pkg/net/http/fcgi/#ErrConnClosed) and
    [`ErrRequestAborted`](/pkg/net/http/fcgi/#ErrRequestAborted),
    to report the corresponding error conditions.
  - The [`net/http/cgi`](/pkg/net/http/cgi/) package
    had a bug that mishandled the values of the environment variables
    `REMOTE_ADDR` and `REMOTE_HOST`.
    This has been fixed.
    Also, starting with Go 1.5 the package sets the `REMOTE_PORT`
    variable.
  - The [`net/mail`](/pkg/net/mail/) package
    adds an [`AddressParser`](/pkg/net/mail/#AddressParser)
    type that can parse mail addresses.
  - The [`net/smtp`](/pkg/net/smtp/) package
    now has a [`TLSConnectionState`](/pkg/net/smtp/#Client.TLSConnectionState)
    accessor to the [`Client`](/pkg/net/smtp/#Client)
    type that returns the client's TLS state.
  - The [`os`](/pkg/os/) package
    has a new [`LookupEnv`](/pkg/os/#LookupEnv) function
    that is similar to [`Getenv`](/pkg/os/#Getenv)
    but can distinguish between an empty environment variable and a missing one.
  - The [`os/signal`](/pkg/os/signal/) package
    adds new [`Ignore`](/pkg/os/signal/#Ignore) and
    [`Reset`](/pkg/os/signal/#Reset) functions.
  - The [`runtime`](/pkg/runtime/),
    [`runtime/trace`](/pkg/runtime/trace/),
    and [`net/http/pprof`](/pkg/net/http/pprof/) packages
    each have new functions to support the tracing facilities described above:
    [`ReadTrace`](/pkg/runtime/#ReadTrace),
    [`StartTrace`](/pkg/runtime/#StartTrace),
    [`StopTrace`](/pkg/runtime/#StopTrace),
    [`Start`](/pkg/runtime/trace/#Start),
    [`Stop`](/pkg/runtime/trace/#Stop), and
    [`Trace`](/pkg/net/http/pprof/#Trace).
    See the respective documentation for details.
  - The [`runtime/pprof`](/pkg/runtime/pprof/) package
    by default now includes overall memory statistics in all memory profiles.
  - The [`strings`](/pkg/strings/) package
    has a new [`Compare`](/pkg/strings/#Compare) function.
    This is present to provide symmetry with the [`bytes`](/pkg/bytes/) package
    but is otherwise unnecessary as strings support comparison natively.
  - The [`WaitGroup`](/pkg/sync/#WaitGroup) implementation in
    package [`sync`](/pkg/sync/)
    now diagnoses code that races a call to [`Add`](/pkg/sync/#WaitGroup.Add)
    against a return from [`Wait`](/pkg/sync/#WaitGroup.Wait).
    If it detects this condition, the implementation panics.
  - In the [`syscall`](/pkg/syscall/) package,
    the Linux `SysProcAttr` struct now has a
    `GidMappingsEnableSetgroups` field, made necessary
    by security changes in Linux 3.19.
    On all Unix systems, the struct also has new `Foreground` and `Pgid` fields
    to provide more control when exec'ing.
    On Darwin, there is now a `Syscall9` function
    to support calls with too many arguments.
  - The [`testing/quick`](/pkg/testing/quick/) will now
    generate `nil` values for pointer types,
    making it possible to use with recursive data structures.
    Also, the package now supports generation of array types.
  - In the [`text/template`](/pkg/text/template/) and
    [`html/template`](/pkg/html/template/) packages,
    integer constants too large to be represented as a Go integer now trigger a
    parse error. Before, they were silently converted to floating point, losing
    precision.
  - Also in the [`text/template`](/pkg/text/template/) and
    [`html/template`](/pkg/html/template/) packages,
    a new [`Option`](/pkg/text/template/#Template.Option) method
    allows customization of the behavior of the template during execution.
    The sole implemented option allows control over how a missing key is
    handled when indexing a map.
    The default, which can now be overridden, is as before: to continue with an invalid value.
  - The [`time`](/pkg/time/) package's
    `Time` type has a new method
    [`AppendFormat`](/pkg/time/#Time.AppendFormat),
    which can be used to avoid allocation when printing a time value.
  - The [`unicode`](/pkg/unicode/) package and associated
    support throughout the system has been upgraded from version 7.0 to
    [Unicode 8.0](https://www.unicode.org/versions/Unicode8.0.0/).

---
Source: The Go project, https://go.dev/doc/go1.5. Licence: BSD 3-Clause, text CC BY 4.0.
