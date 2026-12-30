# Introduction to Go 1.27: Standard library

### New encoding/json/v2 and encoding/json/jsontext packages

Two new packages are now available:

  - The [`encoding/json/v2`](/pkg/encoding/json/v2) package is a major
    revision of [`encoding/json`](/pkg/encoding/json). It provides
    [`Marshal`](/pkg/encoding/json/v2#Marshal),
    [`MarshalWrite`](/pkg/encoding/json/v2#MarshalWrite),
    [`MarshalEncode`](/pkg/encoding/json/v2#MarshalEncode),
    [`Unmarshal`](/pkg/encoding/json/v2#Unmarshal),
    [`UnmarshalRead`](/pkg/encoding/json/v2#UnmarshalRead), and
    [`UnmarshalDecode`](/pkg/encoding/json/v2#UnmarshalDecode),
    all of which accept variadic [`Options`](/pkg/encoding/json/v2#Options)
    arguments to configure marshaling and unmarshaling behavior.

  - The [`encoding/json/jsontext`](/pkg/encoding/json/jsontext) package
    provides lower-level syntactic processing of JSON.
    The [`Encoder`](/pkg/encoding/json/jsontext#Encoder) and
    [`Decoder`](/pkg/encoding/json/jsontext#Decoder) types operate on
    JSON as a sequence of
    [`Token`](/pkg/encoding/json/jsontext#Token) and
    [`Value`](/pkg/encoding/json/jsontext#Value),
    maintaining a state machine to ensure the produced or consumed
    sequence is valid JSON text.

The v2 package chooses stricter, more interoperable defaults than v1:
it rejects invalid UTF-8 in JSON strings and rejects duplicate names within
a JSON object. See the v1 [`encoding/json`](/pkg/encoding/json#hdr-Migrating_to_v2) package
documentation for the complete set of behavioral differences and
the options available to adjust them.

The [`encoding/json`](/pkg/encoding/json) package is now backed by the
v2 implementation. Marshaling and unmarshaling behavior is preserved, but
the exact text of error messages may differ. The package also gains a number of
new [`Options`](/pkg/encoding/json#Options) that can configure v2 to operate
with v1 semantics to avoid requiring a full migration to the new API.
The v1 API will continue to be supported and users are not required to migrate.

Marshal performance is broadly at parity with the previous implementation,
while unmarshal performance is significantly faster.

Users who encounter compatibility problems with the new implementation
may disable it by setting `GOEXPERIMENT=nojsonv2` at build time,
restoring the original v1 implementation.
This opt-out is expected to be removed in a future release.

Some notable changes to `encoding/json/v2` over the course of the `GOEXPERIMENT` include
the following removals:
the `format` tag option ([#79071](/issue/79071)),
the `unknown` tag option ([#77271](/issue/77271)),
the `DiscardUnknownMembers` marshal option ([#77271](/issue/77271)),
and the `SkipFunc` sentinel error ([#74324](/issue/74324)).
In addition, the `inline` tag option was renamed to `embed` ([#79985](/issue/79985)), and
behavior was updated for the [`string`](/pkg/encoding/json/v2#hdr-JSON_Representation_of_Go_structs)
tag option ([#79065](/issue/79065))
and the [`MatchCaseInsensitiveNames`](/pkg/encoding/json/v2#MatchCaseInsensitiveNames)
option ([CL 792780](/cl/792780)).
In `encoding/json/jsontext`, the numeric [`Token`](/pkg/encoding/json/jsontext#Token)
accessors were changed to also return errors ([#77666](/issue/77666)).

See the [proposal issue](/issue/71497) for background and additional detail.
If you need to disable the new implementation, [please file an issue](/issue/new).

### New crypto/mldsa package

The new [`crypto/mldsa`](/pkg/crypto/mldsa) package implements the post-quantum ML-DSA signature
scheme specified in FIPS 204.

[`crypto/x509`](/pkg/crypto/x509) now supports ML-DSA private keys, public keys, and signatures.

[`crypto/tls`](/pkg/crypto/tls) now supports ML-DSA signatures in TLS 1.3, with the new
[`MLDSA44`](/pkg/crypto/tls#MLDSA44), [`MLDSA65`](/pkg/crypto/tls#MLDSA65),
and [`MLDSA87`](/pkg/crypto/tls#MLDSA87) [`SignatureScheme`](/pkg/crypto/tls#SignatureScheme) values.

### New uuid package

The new [`uuid`](/pkg/uuid) package generates and parses UUIDs.

### New experimental simd package

Go 1.27 introduces a new experimental [`simd`](/pkg/simd)
package that provides portable and vector-size-agnostic SIMD
support. It will make use of the hardware instructions
if they are available.
This package is enabled by setting the environment variable
`GOEXPERIMENT=simd` at build time.

The `simd` package is available on all architectures, and provides
vector types of unspecified size such as [`Int8s`](/pkg/simd#Int8s) and [`Float32s`](/pkg/simd#Float32s).
It supports a "scalable" subset of the operations present in the
[`simd/archsimd`](/pkg/simd/archsimd) package
that are hardware-supported or easily emulated across architectures
and vector widths.

See the [proposal issue](/issue/78902) for more details.

### Experimental simd/archsimd package

Go 1.27 continues the experimental support for SIMD operations in
the [`simd/archsimd`](/pkg/simd/archsimd/) package that began in [Go 1.26](/doc/go1.26#simd).
This release revises the amd64 API and adds support for arm64 "Neon" 128-bit SIMD and WebAssembly 128-bit SIMD.
The `simd/archsimd` package is enabled by setting the environment variable
`GOEXPERIMENT=simd` at build time.

This package provides access to architecture-specific SIMD operations.
It supports 128-bit vector types on wasm, arm64, and amd64,
and 256-bit and 512-bit vector types on some amd64 processors.
The API is not yet considered stable.

See the [package documentation](/pkg/simd/archsimd) and the [proposal issue](/issue/73787) for more details.

We intend to provide support for additional architectures in future versions, but the
API is intentionally architecture-specific and thus non-portable.

### Minor changes to the library

#### [`bytes`](/pkg/bytes/)

The new [`CutLast`](/pkg/bytes#CutLast) function slices a `[]byte`
around the last occurrence of a separator.
It can replace and simplify some common uses of [`LastIndex`](/pkg/bytes#LastIndex).

#### [`compress/flate`](/pkg/compress/flate/)

Compression speed is improved in Go 1.27.
The exact encoded output from [`Writer`](/pkg/compress/flate#Writer) may be different from Go 1.26
as a result of the encoder implementation change.
Since DEFLATE is the underlying compression used in [`archive/zip`](/pkg/archive/zip), [`compress/gzip`](/pkg/compress/gzip), [`compress/zlib`](/pkg/compress/zlib), and [`image/png`](/pkg/image/png),
the outputs from those packages may also have changed.

#### [`crypto`](/pkg/crypto/)

The new [`MLDSAMu`](/pkg/crypto#MLDSAMu) [`Hash`](/pkg/crypto#Hash) value
is added for use as a signaling mechanism for External μ ML-DSA signing.

#### [`crypto/ecdsa`](/pkg/crypto/ecdsa/)

[`PrivateKey.Sign`](/pkg/crypto/ecdsa#PrivateKey.Sign) now checks that the length of the hash is correct,
if a non-nil [`SignerOpts`](/pkg/crypto#SignerOpts) is provided.

#### [`crypto/tls`](/pkg/crypto/tls/)

The new [`QUICConfig.ClientHelloInfoConn`](/pkg/crypto/tls#QUICConfig.ClientHelloInfoConn) field specifies the [`net.Conn`](/pkg/net#Conn) to use
for the [`ClientHelloInfo.Conn`](/pkg/crypto/tls#ClientHelloInfo.Conn) field during QUIC server handshakes.

The [`MLKEM1024`](/pkg/crypto/tls#MLKEM1024) key exchange is now supported. It can be enabled by adding it to
[`Config.CurvePreferences`](/pkg/crypto/tls#Config.CurvePreferences).

[`Config.Rand`](/pkg/crypto/tls#Config.Rand) is now deprecated.
For deterministic testing, use [`testing/cryptotest.SetGlobalRandom`](/pkg/testing/cryptotest#SetGlobalRandom).

Post-quantum hybrid key exchanges can now be explicitly enabled in
[`Config.CurvePreferences`](/pkg/crypto/tls#Config.CurvePreferences) even if the `tlsmlkem=0` or `tlssecpmlkem=0` `GODEBUG`
options are used. Those options were always meant to only apply to the default
set used when [`Config.CurvePreferences`](/pkg/crypto/tls#Config.CurvePreferences) is nil.

The new [`ConnectionState.LocalCertificate`](/pkg/crypto/tls#ConnectionState.LocalCertificate)
field contains the certificate chain presented to the connection peer during the handshake.

The `tlsunsafeekm` (added in [Go 1.22](/doc/godebug#go-122)),
`tlsrsakex` (added in [Go 1.22](/doc/godebug#go-122)),
`tls3des` (added in [Go 1.23](/doc/godebug#go-123)),
`tls10server` (added in [Go 1.22](/doc/godebug#go-122)),
and `x509keypairleaf` (added in [Go 1.23](/doc/godebug#go-123))
`GODEBUG` settings have been removed permanently.

The `tlskyber` `GODEBUG` setting (added in [Go 1.23](/doc/godebug#go-123))
was removed in [Go 1.24](/doc/godebug#go-124) but the removal was not
documented in the [release notes for Go 1.24](/doc/go1.24.md) at that time;
it is documented now.

#### [`crypto/x509`](/pkg/crypto/x509/)

When parsing into [`pkix.Name`](/pkg/crypto/x509/pkix#Name) fields,
a wider range of [`pkix.AttributeTypeAndValue.Value`](/pkg/crypto/x509/pkix#AttributeTypeAndValue.Value)
types is now supported, and unknown types are parsed into
[`asn1.RawValue`](/pkg/encoding/asn1#RawValue).

The new [`Certificate.RawSignatureAlgorithm`](/pkg/crypto/x509#Certificate.RawSignatureAlgorithm), [`CertificateRequest.RawSignatureAlgorithm`](/pkg/crypto/x509#CertificateRequest.RawSignatureAlgorithm),
and [`RevocationList.RawSignatureAlgorithm`](/pkg/crypto/x509#RevocationList.RawSignatureAlgorithm) fields expose the DER-encoded
AlgorithmIdentifier of the signature algorithm, including when the
SignatureAlgorithm field is [`UnknownSignatureAlgorithm`](/pkg/crypto/x509#UnknownSignatureAlgorithm).

[`SystemCertPool`](/pkg/crypto/x509#SystemCertPool) now respects SSL_CERT_FILE and SSL_CERT_DIR on Windows and
Darwin. When these environment variables are set, roots are loaded from disk and
instead of using the platform certificate verification APIs, the native Go
verifier is used. This behavior can be disabled with
`GODEBUG=x509sslcertoverrideplatform=0`.

#### [`crypto/x509/pkix`](/pkg/crypto/x509/pkix/)

[`RDNSequence.String`](/pkg/crypto/x509/pkix#RDNSequence.String) (and therefore [`Name.String`](/pkg/crypto/x509/pkix#Name.String)) now renders string-typed
attribute values as strings even when the attribute's OID is unrecognized.
Previously such values were always hex-encoded in their DER form.
See [#33093](/issue/33093).

#### [`database/sql`](/pkg/database/sql/)

The new [`ConvertAssign`](/pkg/database/sql#ConvertAssign) function gives database drivers access
to the type conversions performed by [`Rows.Scan`](/pkg/database/sql#Rows.Scan).

#### [`database/sql/driver`](/pkg/database/sql/driver/)

Drivers may implement the new [`RowsColumnScanner`](/pkg/database/sql/driver#RowsColumnScanner) interface
to scan directly into user-provided destinations.

#### [`go/constant`](/pkg/go/constant/)

The new [`StringLen`](/pkg/go/constant#StringLen) function returns
the length of a string [`Value`](/pkg/go/constant#Value) without
fully constructing the `Value`.

#### [`go/scanner`](/pkg/go/scanner/)

The scanner now allows retrieving the end position of a token via the new [`Scanner.End`](/pkg/go/scanner#Scanner.End) method.

#### [`go/token`](/pkg/go/token/)

[`File`](/pkg/go/token#File) now has a `String` method.

#### [`go/types`](/pkg/go/types/)

The [`Hasher`](/pkg/go/types#Hasher) type is an implementation of
[`maphash.Hasher`](/pkg/maphash#Hasher) for [`Type`](/pkg/go/types#Type)s
that respects the [`Identical`](/pkg/go/types#Identical) equivalence relation, allowing `Types`
to be used in hash tables and similar data structures.
[`HasherIgnoreTags`](/pkg/go/types#HasherIgnoreTags) is the analogous hasher for [`IdenticalIgnoreTags`](/pkg/go/types#IdenticalIgnoreTags).

The `gotypesalias` `GODEBUG` setting (added in [Go 1.22](/doc/godebug#go-122))
has been removed permanently and the package [`go/types`](/pkg/go/types)
now always produces an [`Alias`](/pkg/go/types#Alias) type node for
[alias declarations](/ref/spec#Alias_declarations) irrespective of `GODEBUG` settings.

#### [`hash/maphash`](/pkg/hash/maphash/)

The [`Hasher`](/pkg/hash/maphash#Hasher) interface type defines the contract between values of a
particular type and future hash-based data structures such as hash
tables and Bloom filters; see [#70471](/issue/70471).

The [`ComparableHasher`](/pkg/hash/maphash#ComparableHasher) type provides a
convenient implementation of [`Hasher`](/pkg/hash/maphash#Hasher) for
comparable types where the `Equal` method is defined as `==`.

#### [`math/big`](/pkg/math/big/)

[`Int`](/pkg/math/big#Int) now has a [`Divide`](/pkg/math/big#Int.Divide) method
to compute quotient and remainder of two [`Int`](/pkg/math/big#Int) values.
It supports rounding modes [`Trunc`](/pkg/math/big#Trunc), [`Floor`](/pkg/math/big#Floor),
[`Round`](/pkg/math/big#Round), and [`Ceil`](/pkg/math/big#Ceil).

#### [`math/rand/v2`](/pkg/math/rand/v2/)

[`Rand`](/pkg/math/rand/v2#Rand) now supports a generic method
[`N`](/pkg/math/rand/v2#Rand.N),
matching the behavior of the top-level [`N`](/pkg/math/rand/v2#N) function.

#### [`net`](/pkg/net/)

[`UnixConn`](/pkg/net#UnixConn) read methods now return [`io.EOF`](/pkg/io#EOF) directly instead of wrapping it in [`net.OpError`](/pkg/net#OpError) when the underlying read returns EOF.

#### [`net/http`](/pkg/net/http/)

[`Transport`](/pkg/net/http#Transport) and [`Server`](/pkg/net/http#Server) support TLS ALPN protocol negotiation on
user-provided [`net.Conn`](/pkg/net#Conn) connections which implement a
`ConnectionState() tls.ConnectionState` method.

HTTP/2 server now accepts client priority signals, as defined in RFC 9218,
allowing it to prioritize serving HTTP/2 streams with higher priority. If the
old behavior is preferred, where streams are served in a round-robin manner
regardless of priority, [`Server.DisableClientPriority`](/pkg/net/http#Server.DisableClientPriority) can be set to `true`.

HTTP/1 [`Response.Body`](/pkg/net/http#Response.Body) now automatically drains any unread content upon being
closed, up to a conservative limit, to allow better connection reuse. For most
programs, this change should be a no-op, or result in a performance improvement.
In rare cases, programs that do not benefit from connection reuse might
experience performance degradation if they had been improperly allowing an
excessive amount of idle connections to linger; usually by setting
[`Transport.MaxIdleConns`](/pkg/net/http#Transport.MaxIdleConns) to `0` or using different [`Client`](/pkg/net/http#Client)s for different
requests, thereby bypassing [`Transport.MaxIdleConns`](/pkg/net/http#Transport.MaxIdleConns) limit. In these cases,
setting [`Transport.DisableKeepAlives`](/pkg/net/http#Transport.DisableKeepAlives) to `true` will disable connection reuse.
However, such performance degradation usually indicates improper configuration
or usage of [`Transport`](/pkg/net/http#Transport) or [`Client`](/pkg/net/http#Client) in the first place, and a deeper look would
likely be beneficial.

The new [`Server.MaxHeaderValueCount`](/pkg/net/http#Server.MaxHeaderValueCount)
field allows HTTP servers to control the number of header values that they are
willing to accept. If unset,
[`DefaultMaxHeaderValueCount`](/pkg/net/http#DefaultMaxHeaderValueCount) is
used.

#### [`net/http/httptest`](/pkg/net/http/httptest/)

The new [`NewTestServer`](/pkg/net/http/httptest#NewTestServer) function
creates a [`Server`](/pkg/net/http/httptest#Server) configured to use an in-memory
fake network suitable for use with the [`testing/synctest`](/pkg/testing/synctest) package.

#### [`net/url`](/pkg/net/url/)

The new [`URL.Clone`](/pkg/net/url#URL.Clone) method creates a deep copy of a URL.
The new [`Values.Clone`](/pkg/net/url#Values.Clone) method creates a deep copy of Values.

#### [`runtime/secret`](/pkg/runtime/secret/)

Goroutines that are created while in [secret mode](/pkg/runtime/secret#Do)
will now themselves execute in secret mode.

#### [`strings`](/pkg/strings/)

The new [`CutLast`](/pkg/strings#CutLast) function slices a string
around the last occurrence of a separator.
It can replace and simplify some common uses of [`LastIndex`](/pkg/strings#LastIndex).

#### [`syscall`](/pkg/syscall/)

On Plan 9, the [`Errno`](/pkg/syscall#Errno) type is now defined and
implements the `error` interface, as on other platforms. Plan 9 system
calls return `ErrorString` values, so `Errno` is never returned by this
package on Plan 9. It is defined so that portable code referring to
`syscall.Errno` builds on Plan 9 without build constraints.

#### [`testing/synctest`](/pkg/testing/synctest/)

The new [`Sleep`](/pkg/testing/synctest#Sleep) helper function combines [`time.Sleep`](/pkg/time#Sleep) and [`synctest.Wait`](/pkg/testing/synctest#Wait).

#### [`unicode`](/pkg/unicode/)

The unicode package and associated support throughout the system have been upgraded from Unicode 15 to Unicode 17.
See the [Unicode 16.0.0](https://www.unicode.org/versions/Unicode16.0.0/) and
[Unicode 17.0.0](https://www.unicode.org/versions/Unicode17.0.0/)
release notes for information about the changes.

---
Source: The Go project, https://go.dev/doc/go1.27. Licence: BSD 3-Clause, text CC BY 4.0.
