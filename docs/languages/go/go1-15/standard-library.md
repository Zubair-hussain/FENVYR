# Introduction to Go 1.15: Standard library

### New embedded tzdata package

Go 1.15 includes a new package,
[`time/tzdata`](/pkg/time/tzdata/),
that permits embedding the timezone database into a program.
Importing this package (as `import _ "time/tzdata"`)
permits the program to find timezone information even if the
timezone database is not available on the local system.
You can also embed the timezone database by building
with `-tags timetzdata`.
Either approach increases the size of the program by about 800 KB.

### Cgo

Go 1.15 will translate the C type `EGLConfig` to the
Go type `uintptr`. This change is similar to how Go
1.12 and newer treats `EGLDisplay`, Darwin's CoreFoundation and
Java's JNI types. See the [cgo
documentation](/cmd/cgo/#hdr-Special_cases) for more information.

In Go 1.15.3 and later, cgo will not permit Go code to allocate an
undefined struct type (a C struct defined as just `struct
  S;` or similar) on the stack or heap.
Go code will only be permitted to use pointers to those types.
Allocating an instance of such a struct and passing a pointer, or a
full struct value, to C code was always unsafe and unlikely to work
correctly; it is now forbidden.
The fix is to either rewrite the Go code to use only pointers, or to
ensure that the Go code sees the full definition of the struct by
including the appropriate C header file.

### X.509 CommonName deprecation

The deprecated, legacy behavior of treating the `CommonName`
field on X.509 certificates as a host name when no Subject Alternative Names
are present is now disabled by default. It can be temporarily re-enabled by
adding the value `x509ignoreCN=0` to the `GODEBUG`
environment variable.

Note that if the `CommonName` is an invalid host name, it's always
ignored, regardless of `GODEBUG` settings. Invalid names include
those with any characters other than letters, digits, hyphens and underscores,
and those with empty labels or trailing dots.

### Minor changes to the library

As always, there are various minor changes and updates to the library,
made with the Go 1 [promise of compatibility](/doc/go1compat)
in mind.

#### [bufio](/pkg/bufio/)

When a [`Scanner`](/pkg/bufio/#Scanner) is
used with an invalid
[`io.Reader`](/pkg/io/#Reader) that
incorrectly returns a negative number from `Read`,
the `Scanner` will no longer panic, but will instead
return the new error
[`ErrBadReadCount`](/pkg/bufio/#ErrBadReadCount).

#### [context](/pkg/context/)

Creating a derived `Context` using a nil parent is now explicitly
disallowed. Any attempt to do so with the
[`WithValue`](/pkg/context/#WithValue),
[`WithDeadline`](/pkg/context/#WithDeadline), or
[`WithCancel`](/pkg/context/#WithCancel) functions
will cause a panic.

#### [crypto](/pkg/crypto/)

The `PrivateKey` and `PublicKey` types in the
[`crypto/rsa`](/pkg/crypto/rsa/),
[`crypto/ecdsa`](/pkg/crypto/ecdsa/), and
[`crypto/ed25519`](/pkg/crypto/ed25519/) packages
now have an `Equal` method to compare keys for equivalence
or to make type-safe interfaces for public keys. The method signature
is compatible with
[`go-cmp`'s
definition of equality](https://pkg.go.dev/github.com/google/go-cmp/cmp#Equal).

[`Hash`](/pkg/crypto/#Hash) now implements
[`fmt.Stringer`](/pkg/fmt/#Stringer).

#### [crypto/ecdsa](/pkg/crypto/ecdsa/)

The new [`SignASN1`](/pkg/crypto/ecdsa/#SignASN1)
and [`VerifyASN1`](/pkg/crypto/ecdsa/#VerifyASN1)
functions allow generating and verifying ECDSA signatures in the standard
ASN.1 DER encoding.

#### [crypto/elliptic](/pkg/crypto/elliptic/)

The new [`MarshalCompressed`](/pkg/crypto/elliptic/#MarshalCompressed)
and [`UnmarshalCompressed`](/pkg/crypto/elliptic/#UnmarshalCompressed)
functions allow encoding and decoding NIST elliptic curve points in compressed format.

#### [crypto/rsa](/pkg/crypto/rsa/)

[`VerifyPKCS1v15`](/pkg/crypto/rsa/#VerifyPKCS1v15)
now rejects invalid short signatures with missing leading zeroes, according to RFC 8017.

#### [crypto/tls](/pkg/crypto/tls/)

The new
[`Dialer`](/pkg/crypto/tls/#Dialer)
type and its
[`DialContext`](/pkg/crypto/tls/#Dialer.DialContext)
method permit using a context to both connect and handshake with a TLS server.

The new
[`VerifyConnection`](/pkg/crypto/tls/#Config.VerifyConnection)
callback on the [`Config`](/pkg/crypto/tls/#Config) type
allows custom verification logic for every connection. It has access to the
[`ConnectionState`](/pkg/crypto/tls/#ConnectionState)
which includes peer certificates, SCTs, and stapled OCSP responses.

Auto-generated session ticket keys are now automatically rotated every 24 hours,
with a lifetime of 7 days, to limit their impact on forward secrecy.

Session ticket lifetimes in TLS 1.2 and earlier, where the session keys
are reused for resumed connections, are now limited to 7 days, also to
limit their impact on forward secrecy.

The client-side downgrade protection checks specified in RFC 8446 are now
enforced. This has the potential to cause connection errors for clients
encountering middleboxes that behave like unauthorized downgrade attacks.

[`SignatureScheme`](/pkg/crypto/tls/#SignatureScheme),
[`CurveID`](/pkg/crypto/tls/#CurveID), and
[`ClientAuthType`](/pkg/crypto/tls/#ClientAuthType)
now implement [`fmt.Stringer`](/pkg/fmt/#Stringer).

The [`ConnectionState`](/pkg/crypto/tls/#ConnectionState)
fields `OCSPResponse` and `SignedCertificateTimestamps`
are now repopulated on client-side resumed connections.

[`tls.Conn`](/pkg/crypto/tls/#Conn)
now returns an opaque error on permanently broken connections, wrapping
the temporary
[`net.Error`](/pkg/net/http/#Error). To access the
original `net.Error`, use
[`errors.As`](/pkg/errors/#As) (or
[`errors.Unwrap`](/pkg/errors/#Unwrap)) instead of a
type assertion.

#### [crypto/x509](/pkg/crypto/x509/)

If either the name on the certificate or the name being verified (with
[`VerifyOptions.DNSName`](/pkg/crypto/x509/#VerifyOptions.DNSName)
or [`VerifyHostname`](/pkg/crypto/x509/#Certificate.VerifyHostname))
are invalid, they will now be compared case-insensitively without further
processing (without honoring wildcards or stripping trailing dots).
Invalid names include those with any characters other than letters,
digits, hyphens and underscores, those with empty labels, and names on
certificates with trailing dots.

The new [`CreateRevocationList`](/pkg/crypto/x509/#CreateRevocationList)
function and [`RevocationList`](/pkg/crypto/x509/#RevocationList) type
allow creating RFC 5280-compliant X.509 v2 Certificate Revocation Lists.

[`CreateCertificate`](/pkg/crypto/x509/#CreateCertificate)
now automatically generates the `SubjectKeyId` if the template
is a CA and doesn't explicitly specify one.

[`CreateCertificate`](/pkg/crypto/x509/#CreateCertificate)
now returns an error if the template specifies `MaxPathLen` but is not a CA.

On Unix systems other than macOS, the `SSL_CERT_DIR`
environment variable can now be a colon-separated list.

On macOS, binaries are now always linked against
`Security.framework` to extract the system trust roots,
regardless of whether cgo is available. The resulting behavior should be
more consistent with the OS verifier.

#### [crypto/x509/pkix](/pkg/crypto/x509/pkix/)

[`Name.String`](/pkg/crypto/x509/pkix/#Name.String)
now prints non-standard attributes from
[`Names`](/pkg/crypto/x509/pkix/#Name.Names) if
[`ExtraNames`](/pkg/crypto/x509/pkix/#Name.ExtraNames) is nil.

#### [database/sql](/pkg/database/sql/)

The new [`DB.SetConnMaxIdleTime`](/pkg/database/sql/#DB.SetConnMaxIdleTime)
method allows removing a connection from the connection pool after
it has been idle for a period of time, without regard to the total
lifespan of the connection. The [`DBStats.MaxIdleTimeClosed`](/pkg/database/sql/#DBStats.MaxIdleTimeClosed)
field shows the total number of connections closed due to
`DB.SetConnMaxIdleTime`.

The new [`Row.Err`](/pkg/database/sql/#Row.Err) getter
allows checking for query errors without calling
`Row.Scan`.

#### [database/sql/driver](/pkg/database/sql/driver/)

The new [`Validator`](/pkg/database/sql/driver/#Validator)
interface may be implemented by `Conn` to allow drivers
to signal if a connection is valid or if it should be discarded.

#### [debug/pe](/pkg/debug/pe/)

The package now defines the
`IMAGE_FILE`, `IMAGE_SUBSYSTEM`,
and `IMAGE_DLLCHARACTERISTICS` constants used by the
PE file format.

#### [encoding/asn1](/pkg/encoding/asn1/)

[`Marshal`](/pkg/encoding/asn1/#Marshal) now sorts the components
of SET OF according to X.690 DER.

[`Unmarshal`](/pkg/encoding/asn1/#Unmarshal) now rejects tags and
Object Identifiers which are not minimally encoded according to X.690 DER.

#### [encoding/json](/pkg/encoding/json/)

The package now has an internal limit to the maximum depth of
nesting when decoding. This reduces the possibility that a
deeply nested input could use large quantities of stack memory,
or even cause a "goroutine stack exceeds limit" panic.

#### [flag](/pkg/flag/)

When the `flag` package sees `-h` or `-help`,
and those flags are not defined, it now prints a usage message.
If the [`FlagSet`](/pkg/flag/#FlagSet) was created with
[`ExitOnError`](/pkg/flag/#ExitOnError),
[`FlagSet.Parse`](/pkg/flag/#FlagSet.Parse) would then
exit with a status of 2. In this release, the exit status for `-h`
or `-help` has been changed to 0. In particular, this applies to
the default handling of command line flags.

#### [fmt](/pkg/fmt/)

The printing verbs `%#g` and `%#G` now preserve
trailing zeros for floating-point values.

#### [go/format](/pkg/go/format/)

The [`Source`](/pkg/go/format/#Source) and
[`Node`](/pkg/go/format/#Node) functions
now canonicalize number literal prefixes and exponents as part
of formatting Go source code. This matches the behavior of the
[`gofmt`](/pkg/cmd/gofmt/) command as it
was implemented [since Go 1.13](/doc/go1.13#gofmt).

#### [html/template](/pkg/html/template/)

The package now uses Unicode escapes (`\uNNNN`) in all
JavaScript and JSON contexts. This fixes escaping errors in
`application/ld+json` and `application/json`
contexts.

#### [io/ioutil](/pkg/io/ioutil/)

[`TempDir`](/pkg/io/ioutil/#TempDir) and
[`TempFile`](/pkg/io/ioutil/#TempFile)
now reject patterns that contain path separators.
That is, calls such as `ioutil.TempFile("/tmp",` `"../base*")` will no longer succeed.
This prevents unintended directory traversal.

#### [math/big](/pkg/math/big/)

The new [`Int.FillBytes`](/pkg/math/big/#Int.FillBytes)
method allows serializing to fixed-size pre-allocated byte slices.

#### [math/cmplx](/pkg/math/cmplx/)

The functions in this package were updated to conform to the C99 standard
(Annex G IEC 60559-compatible complex arithmetic) with respect to handling
of special arguments such as infinity, NaN and signed zero.

#### [net](/pkg/net/)

If an I/O operation exceeds a deadline set by
the [`Conn.SetDeadline`](/pkg/net/#Conn),
`Conn.SetReadDeadline`,
or `Conn.SetWriteDeadline` methods, it will now
return an error that is or wraps
[`os.ErrDeadlineExceeded`](/pkg/os/#ErrDeadlineExceeded).
This may be used to reliably detect whether an error is due to
an exceeded deadline.
Earlier releases recommended calling the `Timeout`
method on the error, but I/O operations can return errors for
which `Timeout` returns `true` although a
deadline has not been exceeded.

The new [`Resolver.LookupIP`](/pkg/net/#Resolver.LookupIP)
method supports IP lookups that are both network-specific and accept a context.

#### [net/http](/pkg/net/http/)

Parsing is now stricter as a hardening measure against request smuggling attacks:
non-ASCII white space is no longer trimmed like SP and HTAB, and support for the
"`identity`" `Transfer-Encoding` was dropped.

#### [net/http/httputil](/pkg/net/http/httputil/)

[`ReverseProxy`](/pkg/net/http/httputil/#ReverseProxy)
now supports not modifying the `X-Forwarded-For`
header when the incoming `Request.Header` map entry
for that field is `nil`.

When a Switching Protocol (like WebSocket) request handled by
[`ReverseProxy`](/pkg/net/http/httputil/#ReverseProxy)
is canceled, the backend connection is now correctly closed.

#### [net/http/pprof](/pkg/net/http/pprof/)

All profile endpoints now support a "`seconds`" parameter. When present,
the endpoint profiles for the specified number of seconds and reports the difference.
The meaning of the "`seconds`" parameter in the `cpu` profile and
the trace endpoints is unchanged.

#### [net/url](/pkg/net/url/)

The new [`URL`](/pkg/net/url/#URL) field
`RawFragment` and method [`EscapedFragment`](/pkg/net/url/#URL.EscapedFragment)
provide detail about and control over the exact encoding of a particular fragment.
These are analogous to
`RawPath` and [`EscapedPath`](/pkg/net/url/#URL.EscapedPath).

The new [`URL`](/pkg/net/url/#URL)
method [`Redacted`](/pkg/net/url/#URL.Redacted)
returns the URL in string form with any password replaced with `xxxxx`.

#### [os](/pkg/os/)

If an I/O operation exceeds a deadline set by
the [`File.SetDeadline`](/pkg/os/#File.SetDeadline),
[`File.SetReadDeadline`](/pkg/os/#File.SetReadDeadline),
or [`File.SetWriteDeadline`](/pkg/os/#File.SetWriteDeadline)
methods, it will now return an error that is or wraps
[`os.ErrDeadlineExceeded`](/pkg/os/#ErrDeadlineExceeded).
This may be used to reliably detect whether an error is due to
an exceeded deadline.
Earlier releases recommended calling the `Timeout`
method on the error, but I/O operations can return errors for
which `Timeout` returns `true` although a
deadline has not been exceeded.

Packages `os` and `net` now automatically
retry system calls that fail with `EINTR`. Previously
this led to spurious failures, which became more common in Go
1.14 with the addition of asynchronous preemption. Now this is
handled transparently.

The [`os.File`](/pkg/os/#File) type now
supports a [`ReadFrom`](/pkg/os/#File.ReadFrom)
method. This permits the use of the `copy_file_range`
system call on some systems when using
[`io.Copy`](/pkg/io/#Copy) to copy data
from one `os.File` to another. A consequence is that
[`io.CopyBuffer`](/pkg/io/#CopyBuffer)
will not always use the provided buffer when copying to a
`os.File`. If a program wants to force the use of
the provided buffer, it can be done by writing
`io.CopyBuffer(struct{ io.Writer }{dst}, src, buf)`.

#### [plugin](/pkg/plugin/)

DWARF generation is now supported (and enabled by default) for `-buildmode=plugin` on macOS.

Building with `-buildmode=plugin` is now supported on `freebsd/amd64`.

#### [reflect](/pkg/reflect/)

Package `reflect` now disallows accessing methods of all
non-exported fields, whereas previously it allowed accessing
those of non-exported, embedded fields. Code that relies on the
previous behavior should be updated to instead access the
corresponding promoted method of the enclosing variable.

#### [regexp](/pkg/regexp/)

The new [`Regexp.SubexpIndex`](/pkg/regexp/#Regexp.SubexpIndex)
method returns the index of the first subexpression with the given name
within the regular expression.

#### [runtime](/pkg/runtime/)

Several functions, including
[`ReadMemStats`](/pkg/runtime/#ReadMemStats)
and
[`GoroutineProfile`](/pkg/runtime/#GoroutineProfile),
no longer block if a garbage collection is in progress.

#### [runtime/pprof](/pkg/runtime/pprof/)

The goroutine profile now includes the profile labels associated with each
goroutine at the time of profiling. This feature is not yet implemented for
the profile reported with `debug=2`.

#### [strconv](/pkg/strconv/)

[`FormatComplex`](/pkg/strconv/#FormatComplex) and [`ParseComplex`](/pkg/strconv/#ParseComplex) are added for working with complex numbers.

[`FormatComplex`](/pkg/strconv/#FormatComplex) converts a complex number into a string of the form (a+bi), where a and b are the real and imaginary parts.

[`ParseComplex`](/pkg/strconv/#ParseComplex) converts a string into a complex number of a specified precision. `ParseComplex` accepts complex numbers in the format `N+Ni`.

#### [sync](/pkg/sync/)

The new method
[`Map.LoadAndDelete`](/pkg/sync/#Map.LoadAndDelete)
atomically deletes a key and returns the previous value if present.

The method
[`Map.Delete`](/pkg/sync/#Map.Delete)
is more efficient.

#### [syscall](/pkg/syscall/)

On Unix systems, functions that use
[`SysProcAttr`](/pkg/syscall/#SysProcAttr)
will now reject attempts to set both the `Setctty`
and `Foreground` fields, as they both use
the `Ctty` field but do so in incompatible ways.
We expect that few existing programs set both fields.

Setting the `Setctty` field now requires that the
`Ctty` field be set to a file descriptor number in the
child process, as determined by the `ProcAttr.Files` field.
Using a child descriptor always worked, but there were certain
cases where using a parent file descriptor also happened to work.
Some programs that set `Setctty` will need to change
the value of `Ctty` to use a child descriptor number.

It is [now possible](/pkg/syscall/#Proc.Call) to call
system calls that return floating point values
on `windows/amd64`.

#### [testing](/pkg/testing/)

The `testing.T` type now has a
[`Deadline`](/pkg/testing/#T.Deadline) method
that reports the time at which the test binary will have exceeded its
timeout.

A `TestMain` function is no longer required to call
`os.Exit`. If a `TestMain` function returns,
the test binary will call `os.Exit` with the value returned
by `m.Run`.

The new methods
[`T.TempDir`](/pkg/testing/#T.TempDir) and
[`B.TempDir`](/pkg/testing/#B.TempDir)
return temporary directories that are automatically cleaned up
at the end of the test.

`go` `test` `-v` now groups output by
test name, rather than printing the test name on each line.

#### [text/template](/pkg/text/template/)

[`JSEscape`](/pkg/text/template/#JSEscape) now
consistently uses Unicode escapes (`\u00XX`), which are
compatible with JSON.

#### [time](/pkg/time/)

The new method
[`Ticker.Reset`](/pkg/time/#Ticker.Reset)
supports changing the duration of a ticker.

When returning an error, [`ParseDuration`](/pkg/time/#ParseDuration) now quotes the original value.

---
Source: The Go project, https://go.dev/doc/go1.15. Licence: BSD 3-Clause, text CC BY 4.0.
