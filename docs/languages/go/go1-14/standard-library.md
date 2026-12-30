# Introduction to Go 1.14: Standard library

### New byte sequence hashing package

Go 1.14 includes a new package,
[`hash/maphash`](/pkg/hash/maphash/),
which provides hash functions on byte sequences.
These hash functions are intended to be used to implement hash tables or
other data structures that need to map arbitrary strings or byte
sequences to a uniform distribution on unsigned 64-bit integers.

The hash functions are collision-resistant but not cryptographically secure.

The hash value of a given byte sequence is consistent within a
single process, but will be different in different processes.

### Minor changes to the library

As always, there are various minor changes and updates to the library,
made with the Go 1 [promise of compatibility](/doc/go1compat)
in mind.

#### [crypto/tls](/pkg/crypto/tls/)

Support for SSL version 3.0 (SSLv3) has been removed. Note that SSLv3 is the
[cryptographically broken](https://tools.ietf.org/html/rfc7568)
protocol predating TLS.

TLS 1.3 can't be disabled via the `GODEBUG` environment
variable anymore. Use the
[`Config.MaxVersion`](/pkg/crypto/tls/#Config.MaxVersion)
field to configure TLS versions.

When multiple certificate chains are provided through the
[`Config.Certificates`](/pkg/crypto/tls/#Config.Certificates)
field, the first one compatible with the peer is now automatically
selected. This allows for example providing an ECDSA and an RSA
certificate, and letting the package automatically select the best one.
Note that the performance of this selection is going to be poor unless the
[`Certificate.Leaf`](/pkg/crypto/tls/#Certificate.Leaf)
field is set. The
[`Config.NameToCertificate`](/pkg/crypto/tls/#Config.NameToCertificate)
field, which only supports associating a single certificate with
a give name, is now deprecated and should be left as `nil`.
Similarly the
[`Config.BuildNameToCertificate`](/pkg/crypto/tls/#Config.BuildNameToCertificate)
method, which builds the `NameToCertificate` field
from the leaf certificates, is now deprecated and should not be
called.

The new [`CipherSuites`](/pkg/crypto/tls/#CipherSuites)
and [`InsecureCipherSuites`](/pkg/crypto/tls/#InsecureCipherSuites)
functions return a list of currently implemented cipher suites.
The new [`CipherSuiteName`](/pkg/crypto/tls/#CipherSuiteName)
function returns a name for a cipher suite ID.

The new [
`(*ClientHelloInfo).SupportsCertificate`](/pkg/crypto/tls/#ClientHelloInfo.SupportsCertificate) and
[
`(*CertificateRequestInfo).SupportsCertificate`](/pkg/crypto/tls/#CertificateRequestInfo.SupportsCertificate)
methods expose whether a peer supports a certain certificate.

The `tls` package no longer supports the legacy Next Protocol
Negotiation (NPN) extension and now only supports ALPN. In previous
releases it supported both. There are no API changes and applications
should function identically as before. Most other clients and servers have
already removed NPN support in favor of the standardized ALPN.

RSA-PSS signatures are now used when supported in TLS 1.2 handshakes. This
won't affect most applications, but custom
[`Certificate.PrivateKey`](/pkg/crypto/tls/#Certificate.PrivateKey)
implementations that don't support RSA-PSS signatures will need to use the new
[
`Certificate.SupportedSignatureAlgorithms`](/pkg/crypto/tls/#Certificate.SupportedSignatureAlgorithms)
field to disable them.

[`Config.Certificates`](/pkg/crypto/tls/#Config.Certificates) and
[`Config.GetCertificate`](/pkg/crypto/tls/#Config.GetCertificate)
can now both be nil if
[`Config.GetConfigForClient`](/pkg/crypto/tls/#Config.GetConfigForClient)
is set. If the callbacks return neither certificates nor an error, the
`unrecognized_name` is now sent.

The new [`CertificateRequestInfo.Version`](/pkg/crypto/tls/#CertificateRequestInfo.Version)
field provides the TLS version to client certificates callbacks.

The new `TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256` and
`TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256` constants use
the final names for the cipher suites previously referred to as
`TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305` and
`TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305`.

#### [crypto/x509](/pkg/crypto/x509/)

[`Certificate.CreateCRL`](/pkg/crypto/x509/#Certificate.CreateCRL)
now supports Ed25519 issuers.

#### [debug/dwarf](/pkg/debug/dwarf/)

The `debug/dwarf` package now supports reading DWARF
version 5.

The new
method [`(*Data).AddSection`](/pkg/debug/dwarf/#Data.AddSection)
supports adding arbitrary new DWARF sections from the input file
to the DWARF `Data`.

The new
method [`(*Reader).ByteOrder`](/pkg/debug/dwarf/#Reader.ByteOrder)
returns the byte order of the current compilation unit.
This may be used to interpret attributes that are encoded in the
native ordering, such as location descriptions.

The new
method [`(*LineReader).Files`](/pkg/debug/dwarf/#LineReader.Files)
returns the file name table from a line reader.
This may be used to interpret the value of DWARF attributes such
as `AttrDeclFile`.

#### [encoding/asn1](/pkg/encoding/asn1/)

[`Unmarshal`](/pkg/encoding/asn1/#Unmarshal)
now supports ASN.1 string type BMPString, represented by the new
[`TagBMPString`](/pkg/encoding/asn1/#TagBMPString)
constant.

#### [encoding/json](/pkg/encoding/json/)

The [`Decoder`](/pkg/encoding/json/#Decoder)
type supports a new
method [`InputOffset`](/pkg/encoding/json/#Decoder.InputOffset)
that returns the input stream byte offset of the current
decoder position.

[`Compact`](/pkg/encoding/json/#Compact) no longer
escapes the `U+2028` and `U+2029` characters, which
was never a documented feature. For proper escaping, see [`HTMLEscape`](/pkg/encoding/json/#HTMLEscape).

[`Number`](/pkg/encoding/json/#Number) no longer
accepts invalid numbers, to follow the documented behavior more closely.
If a program needs to accept invalid numbers like the empty string,
consider wrapping the type with [`Unmarshaler`](/pkg/encoding/json/#Unmarshaler).

[`Unmarshal`](/pkg/encoding/json/#Unmarshal)
can now support map keys with string underlying type which implement
[`encoding.TextUnmarshaler`](/pkg/encoding/#TextUnmarshaler).

#### [go/build](/pkg/go/build/)

The [`Context`](/pkg/go/build/#Context)
type has a new field `Dir` which may be used to set
the working directory for the build.
The default is the current directory of the running process.
In module mode, this is used to locate the main module.

#### [go/doc](/pkg/go/doc/)

The new
function [`NewFromFiles`](/pkg/go/doc/#NewFromFiles)
computes package documentation from a list
of `*ast.File`'s and associates examples with the
appropriate package elements.
The new information is available in a new `Examples`
field
in the [`Package`](/pkg/go/doc/#Package), [`Type`](/pkg/go/doc/#Type),
and [`Func`](/pkg/go/doc/#Func) types, and a
new [`Suffix`](/pkg/go/doc/#Example.Suffix)
field in
the [`Example`](/pkg/go/doc/#Example)
type.

#### [io/ioutil](/pkg/io/ioutil/)

[`TempDir`](/pkg/io/ioutil/#TempDir) can now create directories
whose names have predictable prefixes and suffixes.
As with [`TempFile`](/pkg/io/ioutil/#TempFile), if the pattern
contains a '\*', the random string replaces the last '\*'.

#### [log](/pkg/log/)

The
new [`Lmsgprefix`](https://tip.golang.org/pkg/log/#pkg-constants)
flag may be used to tell the logging functions to emit the
optional output prefix immediately before the log message rather
than at the start of the line.

#### [math](/pkg/math/)

The new [`FMA`](/pkg/math/#FMA) function
computes `x*y+z` in floating point with no
intermediate rounding of the `x*y`
computation. Several architectures implement this computation
using dedicated hardware instructions for additional performance.

#### [math/big](/pkg/math/big/)

The [`GCD`](/pkg/math/big/#Int.GCD) method
now allows the inputs `a` and `b` to be
zero or negative.

#### [math/bits](/pkg/math/bits/)

The new functions
[`Rem`](/pkg/math/bits/#Rem),
[`Rem32`](/pkg/math/bits/#Rem32), and
[`Rem64`](/pkg/math/bits/#Rem64)
support computing a remainder even when the quotient overflows.

#### [mime](/pkg/mime/)

The default type of `.js` and `.mjs` files
is now `text/javascript` rather
than `application/javascript`.
This is in accordance
with [an
IETF draft](https://datatracker.ietf.org/doc/draft-ietf-dispatch-javascript-mjs/) that treats `application/javascript` as obsolete.

#### [mime/multipart](/pkg/mime/multipart/)

The
new [`Reader`](/pkg/mime/multipart/#Reader)
method [`NextRawPart`](/pkg/mime/multipart/#Reader.NextRawPart)
supports fetching the next MIME part without transparently
decoding `quoted-printable` data.

#### [net/http](/pkg/net/http/)

The new [`Header`](/pkg/net/http/#Header)
method [`Values`](/pkg/net/http/#Header.Values)
can be used to fetch all values associated with a
canonicalized key.

The
new [`Transport`](/pkg/net/http/#Transport)
field [`DialTLSContext`](/pkg/net/http/#Transport.DialTLSContext)
can be used to specify an optional dial function for creating
TLS connections for non-proxied HTTPS requests.
This new field can be used instead
of [`DialTLS`](/pkg/net/http/#Transport.DialTLS),
which is now considered deprecated; `DialTLS` will
continue to work, but new code should
use `DialTLSContext`, which allows the transport to
cancel dials as soon as they are no longer needed.

On Windows, [`ServeFile`](/pkg/net/http/#ServeFile) now correctly
serves files larger than 2GB.

#### [net/http/httptest](/pkg/net/http/httptest/)

The
new [`Server`](/pkg/net/http/httptest/#Server)
field [`EnableHTTP2`](/pkg/net/http/httptest/#Server.EnableHTTP2)
supports enabling HTTP/2 on the test server.

#### [net/textproto](/pkg/net/textproto/)

The
new [`MIMEHeader`](/pkg/net/textproto/#MIMEHeader)
method [`Values`](/pkg/net/textproto/#MIMEHeader.Values)
can be used to fetch all values associated with a canonicalized
key.

#### [net/url](/pkg/net/url/)

When parsing of a URL fails
(for example by [`Parse`](/pkg/net/url/#Parse)
or [`ParseRequestURI`](/pkg/net/url/#ParseRequestURI)),
the resulting [`Error`](/pkg/net/url/#Error.Error) message
will now quote the unparsable URL.
This provides clearer structure and consistency with other parsing errors.

#### [os/signal](/pkg/os/signal/)

On Windows,
the `CTRL_CLOSE_EVENT`, `CTRL_LOGOFF_EVENT`,
and `CTRL_SHUTDOWN_EVENT` events now generate
a `syscall.SIGTERM` signal, similar to how Control-C
and Control-Break generate a `syscall.SIGINT` signal.

#### [plugin](/pkg/plugin/)

The `plugin` package now supports `freebsd/amd64`.

#### [reflect](/pkg/reflect/)

[`StructOf`](/pkg/reflect#StructOf) now
supports creating struct types with unexported fields, by
setting the `PkgPath` field in
a `StructField` element.

#### [runtime](/pkg/runtime/)

`runtime.Goexit` can no longer be aborted by a
recursive `panic`/`recover`.

On macOS, `SIGPIPE` is no longer forwarded to signal
handlers installed before the Go runtime is initialized.
This is necessary because macOS delivers `SIGPIPE`
[to the main thread](/issue/33384)
rather than the thread writing to the closed pipe.

#### [runtime/pprof](/pkg/runtime/pprof/)

The generated profile no longer includes the pseudo-PCs used for inline
marks. Symbol information of inlined functions is encoded in
[the format](https://github.com/google/pprof/blob/5e96527/proto/profile.proto#L177-L184)
the pprof tool expects. This is a fix for the regression introduced
during recent releases.

#### [strconv](/pkg/strconv/)

The [`NumError`](/pkg/strconv/#NumError)
type now has
an [`Unwrap`](/pkg/strconv/#NumError.Unwrap)
method that may be used to retrieve the reason that a conversion
failed.
This supports using `NumError` values
with [`errors.Is`](/pkg/errors/#Is) to see
if the underlying error
is [`strconv.ErrRange`](/pkg/strconv/#pkg-variables)
or [`strconv.ErrSyntax`](/pkg/strconv/#pkg-variables).

#### [sync](/pkg/sync/)

Unlocking a highly contended `Mutex` now directly
yields the CPU to the next goroutine waiting for
that `Mutex`. This significantly improves the
performance of highly contended mutexes on high CPU count
machines.

#### [testing](/pkg/testing/)

The testing package now supports cleanup functions, called after
a test or benchmark has finished, by calling
[`T.Cleanup`](/pkg/testing#T.Cleanup) or
[`B.Cleanup`](/pkg/testing#B.Cleanup) respectively.

#### [text/template](/pkg/text/template/)

The text/template package now correctly reports errors when a
parenthesized argument is used as a function.
This most commonly shows up in erroneous cases like
`{{if (eq .F "a") or (eq .F "b")}}`.
This should be written as `{{if or (eq .F "a") (eq .F "b")}}`.
The erroneous case never worked as expected, and will now be
reported with an error `can't give argument to non-function`.

[`JSEscape`](/pkg/text/template/#JSEscape) now
escapes the `&` and `=` characters to
mitigate the impact of its output being misused in HTML contexts.

#### [unicode](/pkg/unicode/)

The [`unicode`](/pkg/unicode/) package and associated
support throughout the system has been upgraded from Unicode 11.0 to
[Unicode 12.0](https://www.unicode.org/versions/Unicode12.0.0/),
which adds 554 new characters, including four new scripts, and 61 new emoji.

---
Source: The Go project, https://go.dev/doc/go1.14. Licence: BSD 3-Clause, text CC BY 4.0.
