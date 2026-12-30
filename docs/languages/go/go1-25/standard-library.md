# Introduction to Go 1.25: Standard library

### New testing/synctest package

The new [`testing/synctest`](/pkg/testing/synctest) package
provides support for testing concurrent code.

The [`Test`](/pkg/testing/synctest#Test) function runs a test function in an isolated
"bubble". Within the bubble, time is virtualized: [`time`](/pkg/time) package
functions operate on a fake clock and the clock moves forward instantaneously if
all goroutines in the bubble are blocked.

The [`Wait`](/pkg/testing/synctest#Wait) function waits for all goroutines in the
current bubble to block.

This package was first available in Go 1.24 under `GOEXPERIMENT=synctest`, with
a slightly different API. The experiment has now graduated to general
availability. The old API is still present if `GOEXPERIMENT=synctest` is set,
but will be removed in Go 1.26.

### New experimental encoding/json/v2 package

Go 1.25 includes a new, experimental JSON implementation,
which can be enabled by setting the environment variable
`GOEXPERIMENT=jsonv2` at build time.

When enabled, two new packages are available:
- The [`encoding/json/v2`](/pkg/encoding/json/v2) package is
  a major revision of the `encoding/json` package.
- The [`encoding/json/jsontext`](/pkg/encoding/json/jsontext) package
  provides lower-level processing of JSON syntax.

In addition, when the "jsonv2" GOEXPERIMENT is enabled:
- The [`encoding/json`](/pkg/encoding/json) package
  uses the new JSON implementation.
  Marshaling and unmarshaling behavior is unaffected,
  but the text of errors returned by package function may change.
- The [`encoding/json`](/pkg/encoding/json) package contains
  a number of new options which may be used
  to configure the marshaler and unmarshaler.

The new implementation performs substantially better than
the existing one under many scenarios. In general,
encoding performance is at parity between the implementations
and decoding is substantially faster in the new one.
See the [github.com/go-json-experiment/jsonbench](https://github.com/go-json-experiment/jsonbench)
repository for more detailed analysis.

See the [proposal issue](/issue/71497) for more details.

We encourage users of [`encoding/json`](/pkg/encoding/json) to test
their programs with `GOEXPERIMENT=jsonv2` enabled to help detect
any compatibility issues with the new implementation.

We expect the design of [`encoding/json/v2`](/pkg/encoding/json/v2)
to continue to evolve. We encourage developers to try out the new
API and provide feedback on the [proposal issue](/issue/71497).

### Minor changes to the library

#### [`archive/tar`](/pkg/archive/tar/)

The [`Writer.AddFS`](/pkg/archive/tar#Writer.AddFS) implementation now supports symbolic links
for filesystems that implement [`io/fs.ReadLinkFS`](/pkg/io/fs#ReadLinkFS).

#### [`encoding/asn1`](/pkg/encoding/asn1/)

[`Unmarshal`](/pkg/encoding/asn1#Unmarshal) and [`UnmarshalWithParams`](/pkg/encoding/asn1#UnmarshalWithParams)
now parse the ASN.1 types T61String and BMPString more consistently. This may
result in some previously accepted malformed encodings now being rejected.

#### [`crypto`](/pkg/crypto/)

[`MessageSigner`](/pkg/crypto#MessageSigner) is a new signing interface that can
be implemented by signers that wish to hash the message to be signed themselves.
A new function is also introduced, [`SignMessage`](/pkg/crypto#SignMessage),
which attempts to upgrade a [`Signer`](/pkg/crypto#Signer) interface to
[`MessageSigner`](/pkg/crypto#MessageSigner), using the
[`MessageSigner.SignMessage`](/pkg/crypto#MessageSigner.SignMessage) method if
successful, and [`Signer.Sign`](/pkg/crypto#Signer.Sign) if not. This can be
used when code wishes to support both [`Signer`](/pkg/crypto#Signer) and
[`MessageSigner`](/pkg/crypto#MessageSigner).

Changing the `fips140` [GODEBUG setting](/doc/godebug) after the program has started is now a no-op.
Previously, it was documented as not allowed, and could cause a panic if changed.

SHA-1, SHA-256, and SHA-512 are now slower on amd64 when AVX2 instructions are not available.
All server processors (and most others) produced since 2015 support AVX2.

#### [`crypto/ecdsa`](/pkg/crypto/ecdsa/)

The new [`ParseRawPrivateKey`](/pkg/crypto/ecdsa#ParseRawPrivateKey),
[`ParseUncompressedPublicKey`](/pkg/crypto/ecdsa#ParseUncompressedPublicKey),
[`PrivateKey.Bytes`](/pkg/crypto/ecdsa#PrivateKey.Bytes), and
[`PublicKey.Bytes`](/pkg/crypto/ecdsa#PublicKey.Bytes) functions and methods
implement low-level encodings, replacing the need to use
[`crypto/elliptic`](/pkg/crypto/elliptic) or [`math/big`](/pkg/math/big)
functions and methods.

When FIPS 140-3 mode is enabled, signing is now four times faster, matching the
performance of non-FIPS mode.

#### [`crypto/ed25519`](/pkg/crypto/ed25519/)

When FIPS 140-3 mode is enabled, signing is now four times faster, matching the
performance of non-FIPS mode.

#### [`crypto/elliptic`](/pkg/crypto/elliptic/)

The hidden and undocumented `Inverse` and `CombinedMult` methods on some
[`Curve`](/pkg/crypto/elliptic#Curve) implementations have been removed.

#### [`crypto/rsa`](/pkg/crypto/rsa/)

[`PublicKey`](/pkg/crypto/rsa#PublicKey) no longer claims that the modulus value
is treated as secret. [`VerifyPKCS1v15`](/pkg/crypto/rsa#VerifyPKCS1v15) and
[`VerifyPSS`](/pkg/crypto/rsa#VerifyPSS) already warned that all inputs are
public and could be leaked, and there are mathematical attacks that can recover
the modulus from other public values.

Key generation is now three times faster.

#### [`crypto/sha1`](/pkg/crypto/sha1/)

Hashing is now two times faster on amd64 when SHA-NI instructions are available.

#### [`crypto/sha3`](/pkg/crypto/sha3/)

The new [`SHA3.Clone`](/pkg/crypto/sha3#SHA3.Clone) method implements [`hash.Cloner`](/pkg/hash#Cloner).

Hashing is now two times faster on Apple M processors.

#### [`crypto/tls`](/pkg/crypto/tls/)

The new [`ConnectionState.CurveID`](/pkg/crypto/tls#ConnectionState.CurveID)
field exposes the key exchange mechanism used to establish the connection.

The new [`Config.GetEncryptedClientHelloKeys`](/pkg/crypto/tls#Config.GetEncryptedClientHelloKeys)
callback can be used to set the [`EncryptedClientHelloKey`](/pkg/crypto/tls#EncryptedClientHelloKey)s
for a server to use when a client sends an Encrypted Client Hello extension.

SHA-1 signature algorithms are now disallowed in TLS 1.2 handshakes, per
[RFC 9155](https://www.rfc-editor.org/rfc/rfc9155.html).
They can be re-enabled with the [GODEBUG setting](/doc/godebug) `tlssha1=1`.

When [FIPS 140-3 mode](/doc/security/fips140) is enabled, Extended Master Secret
is now required in TLS 1.2, and Ed25519 and X25519MLKEM768 are now allowed.

TLS servers now prefer the highest supported protocol version, even if it isn't
the client's most preferred protocol version.

Both TLS clients and servers are now stricter in following the specifications
and in rejecting off-spec behavior. Connections with compliant peers should be
unaffected.

#### [`crypto/x509`](/pkg/crypto/x509/)

[`CreateCertificate`](/pkg/crypto/x509#CreateCertificate),
[`CreateCertificateRequest`](/pkg/crypto/x509#CreateCertificateRequest), and
[`CreateRevocationList`](/pkg/crypto/x509#CreateRevocationList) can now accept a
[`crypto.MessageSigner`](/pkg/crypto#MessageSigner) signing interface as well as
[`crypto.Signer`](/pkg/crypto#Signer). This allows these functions to use
signers which implement "one-shot" signing interfaces, where hashing is done as
part of the signing operation, instead of by the caller.

[`CreateCertificate`](/pkg/crypto/x509#CreateCertificate) now uses truncated
SHA-256 to populate the `SubjectKeyId` if it is missing.
The [GODEBUG setting](/doc/godebug) `x509sha256skid=0` reverts to SHA-1.

[`ParseCertificate`](/pkg/crypto/x509#ParseCertificate) now rejects certificates
which contain a BasicConstraints extension that contains a negative pathLenConstraint.

[`ParseCertificate`](/pkg/crypto/x509#ParseCertificate) now handles strings encoded
with the ASN.1 T61String and BMPString types more consistently. This may result in
some previously accepted malformed encodings now being rejected.

#### [`debug/elf`](/pkg/debug/elf/)

The [`debug/elf`](/pkg/debug/elf) package adds two new constants:
- [`PT_RISCV_ATTRIBUTES`](/pkg/debug/elf#PT_RISCV_ATTRIBUTES)
- [`SHT_RISCV_ATTRIBUTES`](/pkg/debug/elf#SHT_RISCV_ATTRIBUTES)
  for RISC-V ELF parsing.

#### [`go/ast`](/pkg/go/ast/)

The [`FilterPackage`](/pkg/ast#FilterPackage), [`PackageExports`](/pkg/ast#PackageExports), and
[`MergePackageFiles`](/pkg/ast#MergePackageFiles) functions, and the [`MergeMode`](/pkg/go/ast#MergeMode) type and its
constants, are all deprecated, as they are for use only with the
long-deprecated [`Object`](/pkg/ast#Object) and [`Package`](/pkg/ast#Package) machinery.

The new [`PreorderStack`](/pkg/go/ast#PreorderStack) function, like [`Inspect`](/pkg/go/ast#Inspect), traverses a syntax
tree and provides control over descent into subtrees, but as a
convenience it also provides the stack of enclosing nodes at each
point.

#### [`go/parser`](/pkg/go/parser/)

The [`ParseDir`](/pkg/go/parser#ParseDir) function is deprecated.

#### [`go/token`](/pkg/go/token/)

The new [`FileSet.AddExistingFiles`](/pkg/go/token#FileSet.AddExistingFiles) method enables existing
[`File`](/pkg/go/token#File)s to be added to a [`FileSet`](/pkg/go/token#FileSet),
or a [`FileSet`](/pkg/go/token#FileSet) to be constructed for an arbitrary
set of [`File`](/pkg/go/token#File)s, alleviating the problems associated with a single global
[`FileSet`](/pkg/go/token#FileSet) in long-lived applications.

#### [`go/types`](/pkg/go/types/)

[`Var`](/pkg/go/types#Var) now has a [`Var.Kind`](/pkg/go/types#Var.Kind) method that classifies the variable as one
of: package-level, receiver, parameter, result, local variable, or
a struct field.

The new [`LookupSelection`](/pkg/go/types#LookupSelection) function looks up the field or method of a
given name and receiver type, like the existing [`LookupFieldOrMethod`](/pkg/go/types#LookupFieldOrMethod)
function, but returns the result in the form of a [`Selection`](/pkg/go/types#Selection).

#### [`hash`](/pkg/hash/)

The new [`XOF`](/pkg/hash#XOF) interface can be implemented by "extendable output
functions", which are hash functions with arbitrary or unlimited output length
such as [SHAKE](/pkg/crypto/sha3#SHAKE).

Hashes implementing the new [`Cloner`](/pkg/hash#Cloner) interface can return a copy of their state.
All standard library [`Hash`](/pkg/hash#Hash) implementations now implement [`Cloner`](/pkg/hash#Cloner).

#### [`hash/maphash`](/pkg/hash/maphash/)

The new [`Hash.Clone`](/pkg/hash/maphash#Hash.Clone) method implements [`hash.Cloner`](/pkg/hash#Cloner).

#### [`io/fs`](/pkg/io/fs/)

A new [`ReadLinkFS`](/pkg/io/fs#ReadLinkFS) interface provides the ability to read symbolic links in a filesystem.

#### [`log/slog`](/pkg/log/slog/)

[`GroupAttrs`](/pkg/log/slog#GroupAttrs) creates a group [`Attr`](/pkg/log/slog#Attr) from a slice of [`Attr`](/pkg/log/slog#Attr) values.

[`Record`](/pkg/log/slog#Record) now has a [`Source`](/pkg/log/slog#Record.Source) method,
returning its source location or nil if unavailable.

#### [`mime/multipart`](/pkg/mime/multipart/)

The new helper function [`FileContentDisposition`](/pkg/mime/multipart#FileContentDisposition) builds multipart
Content-Disposition header fields.

#### [`net`](/pkg/net/)

[`LookupMX`](/pkg/net#LookupMX) and [`Resolver.LookupMX`](/pkg/net#Resolver.LookupMX) now return DNS names that look
like valid IP address, as well as valid domain names.
Previously if a name server returned an IP address as a DNS name,
[`LookupMX`](/pkg/net#LookupMX) would discard it, as required by the RFCs.
However, name servers in practice do sometimes return IP addresses.

On Windows, [`ListenMulticastUDP`](/pkg/net#ListenMulticastUDP) now supports IPv6 addresses.

On Windows, it is now possible to convert between an [`os.File`](/pkg/os#File)
and a network connection. Specifically, the [`FileConn`](/pkg/net#FileConn),
[`FilePacketConn`](/pkg/net#FilePacketConn), and
[`FileListener`](/pkg/net#FileListener) functions are now implemented, and
return a network connection or listener corresponding to an open file.
Similarly, the `File` methods of [`TCPConn`](/pkg/net#TCPConn.File),
[`UDPConn`](/pkg/net#UDPConn.File), [`UnixConn`](/pkg/net#UnixConn.File),
[`IPConn`](/pkg/net#IPConn.File), [`TCPListener`](/pkg/net#TCPListener.File),
and [`UnixListener`](/pkg/net#UnixListener.File) are now implemented, and return
the underlying [`os.File`](/pkg/os#File) of a network connection.

#### [`net/http`](/pkg/net/http/)

The new [`CrossOriginProtection`](/pkg/net/http#CrossOriginProtection) implements protections against [Cross-Site
Request Forgery (CSRF)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/CSRF) by rejecting non-safe cross-origin browser requests.
It uses [modern browser Fetch metadata](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Sec-Fetch-Site), doesn't require tokens
or cookies, and supports origin-based and pattern-based bypasses.

#### [`os`](/pkg/os/)

On Windows, [`NewFile`](/pkg/os#NewFile) now supports handles opened for asynchronous I/O (that is,
[`syscall.FILE_FLAG_OVERLAPPED`](/pkg/syscall#FILE_FLAG_OVERLAPPED) is specified in the [`syscall.CreateFile`](/pkg/syscall#CreateFile) call).
These handles are associated with the Go runtime's I/O completion port,
which provides the following benefits for the resulting [`File`](/pkg/os#File):

- I/O methods ([`File.Read`](/pkg/os#File.Read), [`File.Write`](/pkg/os#File.Write), [`File.ReadAt`](/pkg/os#File.ReadAt), and [`File.WriteAt`](/pkg/os#File.WriteAt)) do not block an OS thread.
- Deadline methods ([`File.SetDeadline`](/pkg/os#File.SetDeadline), [`File.SetReadDeadline`](/pkg/os#File.SetReadDeadline), and [`File.SetWriteDeadline`](/pkg/os#File.SetWriteDeadline)) are supported.

This enhancement is especially beneficial for applications that communicate via named pipes on Windows.

Note that a handle can only be associated with one completion port at a time.
If the handle provided to [`NewFile`](/pkg/os#NewFile) is already associated with a completion port,
the returned [`File`](/pkg/os#File) is downgraded to synchronous I/O mode.
In this case, I/O methods will block an OS thread, and the deadline methods have no effect.

The filesystems returned by [`DirFS`](/pkg/os#DirFS) and [`Root.FS`](/pkg/os#Root.FS) implement the new [`io/fs.ReadLinkFS`](/pkg/io/fs#ReadLinkFS) interface.
[`CopyFS`](/pkg/os#CopyFS) supports symlinks when copying filesystems that implement [`io/fs.ReadLinkFS`](/pkg/io/fs#ReadLinkFS).

The [`Root`](/pkg/os#Root) type supports the following additional methods:

  * [`Root.Chmod`](/pkg/os#Root.Chmod)
  * [`Root.Chown`](/pkg/os#Root.Chown)
  * [`Root.Chtimes`](/pkg/os#Root.Chtimes)
  * [`Root.Lchown`](/pkg/os#Root.Lchown)
  * [`Root.Link`](/pkg/os#Root.Link)
  * [`Root.MkdirAll`](/pkg/os#Root.MkdirAll)
  * [`Root.ReadFile`](/pkg/os#Root.ReadFile)
  * [`Root.Readlink`](/pkg/os#Root.Readlink)
  * [`Root.RemoveAll`](/pkg/os#Root.RemoveAll)
  * [`Root.Rename`](/pkg/os#Root.Rename)
  * [`Root.Symlink`](/pkg/os#Root.Symlink)
  * [`Root.WriteFile`](/pkg/os#Root.WriteFile)

#### [`reflect`](/pkg/reflect/)

The new [`TypeAssert`](/pkg/reflect#TypeAssert) function permits converting a [`Value`](/pkg/reflect#Value) directly to a Go value
of the given type. This is like using a type assertion on the result of [`Value.Interface`](/pkg/reflect#Value.Interface),
but avoids unnecessary memory allocations.

#### [`regexp/syntax`](/pkg/regexp/syntax/)

The `\p{name}` and `\P{name}` character class syntaxes now accept the names
Any, ASCII, Assigned, Cn, and LC, as well as Unicode category aliases like `\p{Letter}` for `\pL`.
Following [Unicode TR18](https://unicode.org/reports/tr18/), they also now use
case-insensitive name lookups, ignoring spaces, underscores, and hyphens.

#### [`runtime`](/pkg/runtime/)

Cleanup functions scheduled by [`AddCleanup`](/pkg/runtime#AddCleanup) are now executed
concurrently and in parallel, making cleanups more viable for heavy
use like the [`unique`](/pkg/unique) package. Note that individual cleanups should
still shunt their work to a new goroutine if they must execute or
block for a long time to avoid blocking the cleanup queue.

A new `GODEBUG=checkfinalizers=1` setting helps find common issues with
finalizers and cleanups, such as those described [in the GC
guide](/doc/gc-guide#Finalizers_cleanups_and_weak_pointers).
In this mode, the runtime runs diagnostics on each garbage collection cycle,
and will also regularly report the finalizer and
cleanup queue lengths to stderr to help identify issues with
long-running finalizers and/or cleanups.
See the [GODEBUG documentation](https://pkg.go.dev/runtime#hdr-Environment_Variables)
for more details.

The new [`SetDefaultGOMAXPROCS`](/pkg/runtime#SetDefaultGOMAXPROCS) function sets `GOMAXPROCS` to the runtime
default value, as if the `GOMAXPROCS` environment variable is not set. This is
useful for enabling the [new `GOMAXPROCS` default](#container-aware-gomaxprocs) if it has been
disabled by the `GOMAXPROCS` environment variable or a prior call to
[`GOMAXPROCS`](/pkg/runtime#GOMAXPROCS).

#### [`runtime/pprof`](/pkg/runtime/pprof/)

The mutex profile for contention on runtime-internal locks now correctly points
to the end of the critical section that caused the delay. This matches the
profile's behavior for contention on `sync.Mutex` values. The
`runtimecontentionstacks` setting for `GODEBUG`, which allowed opting in to the
unusual behavior of Go 1.22 through 1.24 for this part of the profile, is now
gone.

#### [`sync`](/pkg/sync/)

The new [`WaitGroup.Go`](/pkg/sync#WaitGroup.Go) method
makes the common pattern of creating and counting goroutines more convenient.

#### [`testing`](/pkg/testing/)

The new methods [`T.Attr`](/pkg/testing#T.Attr), [`B.Attr`](/pkg/testing#B.Attr), and [`F.Attr`](/pkg/testing#F.Attr) emit an
attribute to the test log. An attribute is an arbitrary
key and value associated with a test.

For example, in a test named `TestF`,
`t.Attr("key", "value")` emits:

```
=== ATTR  TestF key value
```

With the `-json` flag, attributes appear as a new "attr" action.

The new [`Output`](/pkg/testing#T.Output) method of [`T`](/pkg/testing#T), [`B`](/pkg/testing#B) and [`F`](/pkg/testing#F) provides an [`io.Writer`](/pkg/io#Writer)
that writes to the same test output stream as [`TB.Log`](/pkg/testing#TB.Log).
Like `TB.Log`, the output is indented, but it does not include the file and line number.

The [`AllocsPerRun`](/pkg/testing#AllocsPerRun) function now panics
if parallel tests are running.
The result of [`AllocsPerRun`](/pkg/testing#AllocsPerRun) is inherently
flaky if other tests are running.
The new panicking behavior helps catch such bugs.

#### [`testing/fstest`](/pkg/testing/fstest/)

[`MapFS`](/pkg/testing/fstest#MapFS) implements the new [`io/fs.ReadLinkFS`](/pkg/io/fs#ReadLinkFS) interface.
[`TestFS`](/pkg/testing/fstest#TestFS) will verify the functionality of the [`io/fs.ReadLinkFS`](/pkg/io/fs#ReadLinkFS) interface if implemented.
[`TestFS`](/pkg/testing/fstest#TestFS) will no longer follow symlinks to avoid unbounded recursion.

#### [`unicode`](/pkg/unicode/)

The new [`CategoryAliases`](/pkg/unicode#CategoryAliases) map provides access to category alias names, such as “Letter” for “L”.

The new categories [`Cn`](/pkg/unicode#Cn) and [`LC`](/pkg/unicode#LC) define unassigned codepoints and cased letters, respectively.
These have always been defined by Unicode but were inadvertently omitted in earlier versions of Go.
The [`C`](/pkg/unicode#C) category now includes [`Cn`](/pkg/unicode#Cn), meaning it has added all unassigned code points.

#### [`unique`](/pkg/unique/)

The [`unique`](/pkg/unique) package now reclaims interned values more eagerly,
more efficiently, and in parallel. As a consequence, applications using
[`Make`](/pkg/unique#Make) are now less likely to experience memory blow-up when lots of
truly unique values are interned.

Values passed to [`Make`](/pkg/unique#Make) containing [`Handle`](/pkg/unique#Handle)s previously required multiple
garbage collection cycles to collect, proportional to the depth of the chain
of [`Handle`](/pkg/unique#Handle) values. Now, once
unused, they are collected promptly in a single cycle.

---
Source: The Go project, https://go.dev/doc/go1.25. Licence: BSD 3-Clause, text CC BY 4.0.
