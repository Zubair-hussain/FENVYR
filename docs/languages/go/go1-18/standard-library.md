# Introduction to Go 1.18: Standard library

### New `debug/buildinfo` package

The new [`debug/buildinfo`](/pkg/debug/buildinfo) package
provides access to module versions, version control information, and build
flags embedded in executable files built by the `go` command.
The same information is also available via
[`runtime/debug.ReadBuildInfo`](/pkg/runtime/debug#ReadBuildInfo)
for the currently running binary and via `go`
`version` `-m` on the command line.

### New `net/netip` package

The new [`net/netip`](/pkg/net/netip/)
package defines a new IP address type, [`Addr`](/pkg/net/netip/#Addr).
Compared to the existing
[`net.IP`](/pkg/net/#IP) type, the `netip.Addr` type takes less
memory, is immutable, and is comparable so it supports `==`
and can be used as a map key.

In addition to `Addr`, the package defines
[`AddrPort`](/pkg/net/netip/#AddrPort), representing
an IP and port, and
[`Prefix`](/pkg/net/netip/#Prefix), representing
a network CIDR prefix.

The package also defines several functions to create and examine
these new types:
[`AddrFrom4`](/pkg/net/netip#AddrFrom4),
[`AddrFrom16`](/pkg/net/netip#AddrFrom16),
[`AddrFromSlice`](/pkg/net/netip#AddrFromSlice),
[`AddrPortFrom`](/pkg/net/netip#AddrPortFrom),
[`IPv4Unspecified`](/pkg/net/netip#IPv4Unspecified),
[`IPv6LinkLocalAllNodes`](/pkg/net/netip#IPv6LinkLocalAllNodes),
[`IPv6Unspecified`](/pkg/net/netip#IPv6Unspecified),
[`MustParseAddr`](/pkg/net/netip#MustParseAddr),
[`MustParseAddrPort`](/pkg/net/netip#MustParseAddrPort),
[`MustParsePrefix`](/pkg/net/netip#MustParsePrefix),
[`ParseAddr`](/pkg/net/netip#ParseAddr),
[`ParseAddrPort`](/pkg/net/netip#ParseAddrPort),
[`ParsePrefix`](/pkg/net/netip#ParsePrefix),
[`PrefixFrom`](/pkg/net/netip#PrefixFrom).

The [`net`](/pkg/net/) package includes new
methods that parallel existing methods, but
return `netip.AddrPort` instead of the
heavier-weight [`net.IP`](/pkg/net/#IP) or
[`*net.UDPAddr`](/pkg/net/#UDPAddr) types:
[`Resolver.LookupNetIP`](/pkg/net/#Resolver.LookupNetIP),
[`UDPConn.ReadFromUDPAddrPort`](/pkg/net/#UDPConn.ReadFromUDPAddrPort),
[`UDPConn.ReadMsgUDPAddrPort`](/pkg/net/#UDPConn.ReadMsgUDPAddrPort),
[`UDPConn.WriteToUDPAddrPort`](/pkg/net/#UDPConn.WriteToUDPAddrPort),
[`UDPConn.WriteMsgUDPAddrPort`](/pkg/net/#UDPConn.WriteMsgUDPAddrPort).
The new `UDPConn` methods support allocation-free I/O.

The `net` package also now includes functions and methods
to convert between the existing
[`TCPAddr`](/pkg/net/#TCPAddr)/[`UDPAddr`](/pkg/net/#UDPAddr)
types and `netip.AddrPort`:
[`TCPAddrFromAddrPort`](/pkg/net/#TCPAddrFromAddrPort),
[`UDPAddrFromAddrPort`](/pkg/net/#UDPAddrFromAddrPort),
[`TCPAddr.AddrPort`](/pkg/net/#TCPAddr.AddrPort),
[`UDPAddr.AddrPort`](/pkg/net/#UDPAddr.AddrPort).

### TLS 1.0 and 1.1 disabled by default client-side

If [`Config.MinVersion`](/pkg/crypto/tls/#Config.MinVersion)
is not set, it now defaults to TLS 1.2 for client connections. Any safely
up-to-date server is expected to support TLS 1.2, and browsers have required
it since 2020. TLS 1.0 and 1.1 are still supported by setting
`Config.MinVersion` to `VersionTLS10`.
The server-side default is unchanged at TLS 1.0.

The default can be temporarily reverted to TLS 1.0 by setting the
`GODEBUG=tls10default=1` environment variable.
This option will be removed in Go 1.19.

### Rejecting SHA-1 certificates

`crypto/x509` will now
reject certificates signed with the SHA-1 hash function. This doesn't
apply to self-signed root certificates. Practical attacks against SHA-1
[have been demonstrated since 2017](https://shattered.io/) and publicly
trusted Certificate Authorities have not issued SHA-1 certificates since 2015.

This can be temporarily reverted by setting the
`GODEBUG=x509sha1=1` environment variable.
This option will be removed in a future release.

### Minor changes to the library

As always, there are various minor changes and updates to the library,
made with the Go 1 [promise of compatibility](/doc/go1compat)
in mind.

#### [bufio](/pkg/bufio/)

The new [`Writer.AvailableBuffer`](/pkg/bufio#Writer.AvailableBuffer)
method returns an empty buffer with a possibly non-empty capacity for use
with append-like APIs. After appending, the buffer can be provided to a
succeeding `Write` call and possibly avoid any copying.

The [`Reader.Reset`](/pkg/bufio#Reader.Reset) and
[`Writer.Reset`](/pkg/bufio#Writer.Reset) methods
now use the default buffer size when called on objects with a
`nil` buffer.

#### [bytes](/pkg/bytes/)

The new [`Cut`](/pkg/bytes/#Cut) function
slices a `[]byte` around a separator. It can replace
and simplify many common uses of
[`Index`](/pkg/bytes/#Index),
[`IndexByte`](/pkg/bytes/#IndexByte),
[`IndexRune`](/pkg/bytes/#IndexRune),
and [`SplitN`](/pkg/bytes/#SplitN).

[`Trim`](/pkg/bytes/#Trim), [`TrimLeft`](/pkg/bytes/#TrimLeft),
and [`TrimRight`](/pkg/bytes/#TrimRight) are now allocation free and, especially for
small ASCII cutsets, up to 10 times faster.

The [`Title`](/pkg/bytes/#Title) function is now deprecated. It doesn't
handle Unicode punctuation and language-specific capitalization rules, and is superseded by the
[golang.org/x/text/cases](https://golang.org/x/text/cases) package.

#### [crypto/elliptic](/pkg/crypto/elliptic/)

The [`P224`](/pkg/crypto/elliptic#P224),
[`P384`](/pkg/crypto/elliptic#P384), and
[`P521`](/pkg/crypto/elliptic#P521) curve
implementations are now all backed by code generated by the
[addchain](https://github.com/mmcloughlin/addchain) and
[fiat-crypto](https://github.com/mit-plv/fiat-crypto)
projects, the latter of which is based on a formally-verified model
of the arithmetic operations. They now use safer complete formulas
and internal APIs. P-224 and P-384 are now approximately four times
faster. All specific curve implementations are now constant-time.

Operating on invalid curve points (those for which the
`IsOnCurve` method returns false, and which are never returned
by [`Unmarshal`](/pkg/crypto/elliptic#Unmarshal) or
a `Curve` method operating on a valid point) has always been
undefined behavior, can lead to key recovery attacks, and is now
unsupported by the new backend. If an invalid point is supplied to a
`P224`, `P384`, or `P521` method, that
method will now return a random point. The behavior might change to an
explicit panic in a future release.

#### [crypto/tls](/pkg/crypto/tls/)

The new [`Conn.NetConn`](/pkg/crypto/tls/#Conn.NetConn)
method allows access to the underlying
[`net.Conn`](/pkg/net#Conn).

#### [crypto/x509](/pkg/crypto/x509)

[`Certificate.Verify`](/pkg/crypto/x509/#Certificate.Verify)
now uses platform APIs to verify certificate validity on macOS and iOS when it
is called with a nil
[`VerifyOpts.Roots`](/pkg/crypto/x509/#VerifyOpts.Roots)
or when using the root pool returned from
[`SystemCertPool`](/pkg/crypto/x509/#SystemCertPool).

[`SystemCertPool`](/pkg/crypto/x509/#SystemCertPool)
is now available on Windows.

On Windows, macOS, and iOS, when a
[`CertPool`](/pkg/crypto/x509/#CertPool) returned by
[`SystemCertPool`](/pkg/crypto/x509/#SystemCertPool)
has additional certificates added to it,
[`Certificate.Verify`](/pkg/crypto/x509/#Certificate.Verify)
will do two verifications: one using the platform verifier APIs and the
system roots, and one using the Go verifier and the additional roots.
Chains returned by the platform verifier APIs will be prioritized.

[`CertPool.Subjects`](/pkg/crypto/x509/#CertPool.Subjects)
is deprecated. On Windows, macOS, and iOS the
[`CertPool`](/pkg/crypto/x509/#CertPool) returned by
[`SystemCertPool`](/pkg/crypto/x509/#SystemCertPool)
will return a pool which does not include system roots in the slice
returned by `Subjects`, as a static list can't appropriately
represent the platform policies and might not be available at all from the
platform APIs.

Support for signing certificates using signature algorithms that depend on the
MD5 hash (`MD5WithRSA`) may be removed in Go 1.19.

#### [debug/dwarf](/pkg/debug/dwarf/)

The [`StructField`](/pkg/debug/dwarf#StructField)
and [`BasicType`](/pkg/debug/dwarf#BasicType)
structs both now have a `DataBitOffset` field, which
holds the value of the `DW_AT_data_bit_offset`
attribute if present.

#### [debug/elf](/pkg/debug/elf/)

The [`R_PPC64_RELATIVE`](/pkg/debug/elf/#R_PPC64_RELATIVE)
constant has been added.

#### [debug/plan9obj](/pkg/debug/plan9obj/)

The [File.Symbols](/pkg/debug/plan9obj#File.Symbols)
method now returns the new exported error
value [ErrNoSymbols](/pkg/debug/plan9obj#ErrNoSymbols)
if the file has no symbol section.

#### [embed](/pkg/embed/)

A [`go:embed`](/pkg/embed#hdr-Directives)
directive may now start with `all:` to include files
whose names start with dot or underscore.

#### [go/ast](/pkg/go/ast/)

Per the proposal
[
Additions to go/ast and go/token to support parameterized functions and types
](https://go.googlesource.com/proposal/+/master/design/47781-parameterized-go-ast.md)
the following additions are made to the [`go/ast`](/pkg/go/ast) package:

  - the [`FuncType`](/pkg/go/ast/#FuncType)
    and [`TypeSpec`](/pkg/go/ast/#TypeSpec)
    nodes have a new field `TypeParams` to hold type parameters, if any.
  - The new expression node [`IndexListExpr`](/pkg/go/ast/#IndexListExpr)
    represents index expressions with multiple indices, used for function and type instantiations
    with more than one explicit type argument.

#### [go/constant](/pkg/go/constant/)

The new [`Kind.String`](/pkg/go/constant/#Kind.String)
method returns a human-readable name for the receiver kind.

#### [go/token](/pkg/go/token/)

The new constant [`TILDE`](/pkg/go/token/#TILDE)
represents the `~` token per the proposal
[
Additions to go/ast and go/token to support parameterized functions and types
](https://go.googlesource.com/proposal/+/master/design/47781-parameterized-go-ast.md).

#### [go/types](/pkg/go/types/)

The new [`Config.GoVersion`](/pkg/go/types/#Config.GoVersion)
field sets the accepted Go language version.

Per the proposal
[
Additions to go/types to support type parameters
](https://go.googlesource.com/proposal/+/master/design/47916-parameterized-go-types.md)
the following additions are made to the [`go/types`](/pkg/go/types) package:

  - The new type
    [`TypeParam`](/pkg/go/types/#TypeParam), factory function
    [`NewTypeParam`](/pkg/go/types/#NewTypeParam),
    and associated methods are added to represent a type parameter.
  - The new type
    [`TypeParamList`](/pkg/go/types/#TypeParamList) holds a list of
    type parameters.
  - The new type
    [`TypeList`](/pkg/go/types/#TypeList) holds a list of types.
  - The new factory function
    [`NewSignatureType`](/pkg/go/types/#NewSignatureType) allocates a
    [`Signature`](/pkg/go/types/#Signature) with
    (receiver or function) type parameters.
    To access those type parameters, the `Signature` type has two new methods
    [`Signature.RecvTypeParams`](/pkg/go/types/#Signature.RecvTypeParams) and
    [`Signature.TypeParams`](/pkg/go/types/#Signature.TypeParams).
  - [`Named`](/pkg/go/types/#Named) types have four new methods:
    [`Named.Origin`](/pkg/go/types/#Named.Origin) to get the original
    parameterized types of instantiated types,
    [`Named.TypeArgs`](/pkg/go/types/#Named.TypeArgs) and
    [`Named.TypeParams`](/pkg/go/types/#Named.TypeParams) to get the
    type arguments or type parameters of an instantiated or parameterized type, and
    [`Named.SetTypeParams`](/pkg/go/types/#Named.TypeParams) to set the
    type parameters (for instance, when importing a named type where allocation of the named
    type and setting of type parameters cannot be done simultaneously due to possible cycles).
  - The [`Interface`](/pkg/go/types/#Interface) type has four new methods:
    [`Interface.IsComparable`](/pkg/go/types/#Interface.IsComparable) and
    [`Interface.IsMethodSet`](/pkg/go/types/#Interface.IsMethodSet) to
    query properties of the type set defined by the interface, and
    [`Interface.MarkImplicit`](/pkg/go/types/#Interface.MarkImplicit) and
    [`Interface.IsImplicit`](/pkg/go/types/#Interface.IsImplicit) to set
    and test whether the interface is an implicit interface around a type constraint literal.
  - The new types
    [`Union`](/pkg/go/types/#Union) and
    [`Term`](/pkg/go/types/#Term), factory functions
    [`NewUnion`](/pkg/go/types/#NewUnion) and
    [`NewTerm`](/pkg/go/types/#NewTerm), and associated
    methods are added to represent type sets in interfaces.
  - The new function
    [`Instantiate`](/pkg/go/types/#Instantiate)
    instantiates a parameterized type.
  - The new [`Info.Instances`](/pkg/go/types/#Info.Instances)
    map records function and type instantiations through the new
    [`Instance`](/pkg/go/types/#Instance) type.
  -
    The new type [`ArgumentError`](/pkg/go/types/#ArgumentError)
    and associated methods are added to represent an error related to a type argument.
  -
    The new type [`Context`](/pkg/go/types/#Context) and factory function
    [`NewContext`](/pkg/go/types/#NewContext)
    are added to facilitate sharing of identical type instances
    across type-checked packages, via the new
    [`Config.Context`](/pkg/go/types/#Config.Context)
    field.

The predicates
[`AssignableTo`](/pkg/go/types/#AssignableTo),
[`ConvertibleTo`](/pkg/go/types/#ConvertibleTo),
[`Implements`](/pkg/go/types/#Implements),
[`Identical`](/pkg/go/types/#Identical),
[`IdenticalIgnoreTags`](/pkg/go/types/#IdenticalIgnoreTags), and
[`AssertableTo`](/pkg/go/types/#AssertableTo)
now also work with arguments that are or contain generalized interfaces,
i.e. interfaces that may only be used as type constraints in Go code.
Note that the behavior of `AssignableTo`,
`ConvertibleTo`, `Implements`, and
`AssertableTo` is undefined with arguments that are
uninstantiated generic types, and `AssertableTo` is undefined
if the first argument is a generalized interface.

#### [html/template](/pkg/html/template/)

Within a `range` pipeline the new
`{{break}}` command will end the loop early and the
new `{{continue}}` command will immediately start the
next loop iteration.

The `and` function no longer always evaluates all arguments; it
stops evaluating arguments after the first argument that evaluates to
false. Similarly, the `or` function now stops evaluating
arguments after the first argument that evaluates to true. This makes a
difference if any of the arguments is a function call.

#### [image/draw](/pkg/image/draw/)

The `Draw` and `DrawMask` fallback implementations
(used when the arguments are not the most common image types) are now
faster when those arguments implement the optional
[`draw.RGBA64Image`](/pkg/image/draw/#RGBA64Image)
and [`image.RGBA64Image`](/pkg/image/#RGBA64Image)
interfaces that were added in Go 1.17.

#### [net](/pkg/net/)

[`net.Error.Temporary`](/pkg/net#Error) has been deprecated.

#### [net/http](/pkg/net/http/)

On WebAssembly targets, the `Dial`, `DialContext`,
`DialTLS` and `DialTLSContext` method fields in
[`Transport`](/pkg/net/http/#Transport)
will now be correctly used, if specified, for making HTTP requests.

The new
[`Cookie.Valid`](/pkg/net/http#Cookie.Valid)
method reports whether the cookie is valid.

The new
[`MaxBytesHandler`](/pkg/net/http#MaxBytesHandler)
function creates a `Handler` that wraps its
`ResponseWriter` and `Request.Body` with a
[`MaxBytesReader`](/pkg/net/http#MaxBytesReader).

When looking up a domain name containing non-ASCII characters,
the Unicode-to-ASCII conversion is now done in accordance with
Nontransitional Processing as defined in the
[Unicode IDNA
Compatibility Processing](https://unicode.org/reports/tr46/) standard (UTS #46). The
interpretation of four distinct runes are changed: ß, ς,
zero-width joiner U+200D, and zero-width non-joiner
U+200C. Nontransitional Processing is consistent with most
applications and web browsers.

#### [os/user](/pkg/os/user/)

[`User.GroupIds`](/pkg/os/user#User.GroupIds)
now uses a Go native implementation when cgo is not available.

#### [reflect](/pkg/reflect/)

The new
[`Value.SetIterKey`](/pkg/reflect/#Value.SetIterKey)
and [`Value.SetIterValue`](/pkg/reflect/#Value.SetIterValue)
methods set a Value using a map iterator as the source. They are equivalent to
`Value.Set(iter.Key())` and `Value.Set(iter.Value())`, but
do fewer allocations.

The new
[`Value.UnsafePointer`](/pkg/reflect/#Value.UnsafePointer)
method returns the Value's value as an [`unsafe.Pointer`](/pkg/unsafe/#Pointer).
This allows callers to migrate from [`Value.UnsafeAddr`](/pkg/reflect/#Value.UnsafeAddr)
and [`Value.Pointer`](/pkg/reflect/#Value.Pointer)
to eliminate the need to perform uintptr to unsafe.Pointer conversions at the callsite (as unsafe.Pointer rules require).

The new
[`MapIter.Reset`](/pkg/reflect/#MapIter.Reset)
method changes its receiver to iterate over a
different map. The use of
[`MapIter.Reset`](/pkg/reflect/#MapIter.Reset)
allows allocation-free iteration
over many maps.

A number of methods (
[`Value.CanInt`](/pkg/reflect#Value.CanInt),
[`Value.CanUint`](/pkg/reflect#Value.CanUint),
[`Value.CanFloat`](/pkg/reflect#Value.CanFloat),
[`Value.CanComplex`](/pkg/reflect#Value.CanComplex)
)
have been added to
[`Value`](/pkg/reflect#Value)
to test if a conversion is safe.

[`Value.FieldByIndexErr`](/pkg/reflect#Value.FieldByIndexErr)
has been added to avoid the panic that occurs in
[`Value.FieldByIndex`](/pkg/reflect#Value.FieldByIndex)
when stepping through a nil pointer to an embedded struct.

[`reflect.Ptr`](/pkg/reflect#Ptr) and
[`reflect.PtrTo`](/pkg/reflect#PtrTo)
have been renamed to
[`reflect.Pointer`](/pkg/reflect#Pointer) and
[`reflect.PointerTo`](/pkg/reflect#PointerTo),
respectively, for consistency with the rest of the reflect package.
The old names will continue to work, but will be deprecated in a
future Go release.

#### [regexp](/pkg/regexp/)

[`regexp`](/pkg/regexp/)
now treats each invalid byte of a UTF-8 string as `U+FFFD`.

#### [runtime/debug](/pkg/runtime/debug/)

The [`BuildInfo`](/pkg/runtime/debug#BuildInfo)
struct has two new fields, containing additional information
about how the binary was built:

  - [`GoVersion`](/pkg/runtime/debug#BuildInfo.GoVersion)
    holds the version of Go used to build the binary.
  - [`Settings`](/pkg/runtime/debug#BuildInfo.Settings)
    is a slice of
    [`BuildSettings`](/pkg/runtime/debug#BuildSettings)
    structs holding key/value pairs describing the build.

#### [runtime/pprof](/pkg/runtime/pprof/)

The CPU profiler now uses per-thread timers on Linux. This increases the
maximum CPU usage that a profile can observe, and reduces some forms of
bias.

#### [strconv](/pkg/strconv/)

[`strconv.Unquote`](/pkg/strconv/#strconv.Unquote)
now rejects Unicode surrogate halves.

#### [strings](/pkg/strings/)

The new [`Cut`](/pkg/strings/#Cut) function
slices a `string` around a separator. It can replace
and simplify many common uses of
[`Index`](/pkg/strings/#Index),
[`IndexByte`](/pkg/strings/#IndexByte),
[`IndexRune`](/pkg/strings/#IndexRune),
and [`SplitN`](/pkg/strings/#SplitN).

The new [`Clone`](/pkg/strings/#Clone) function copies the input
`string` without the returned cloned `string` referencing
the input string's memory.

[`Trim`](/pkg/strings/#Trim), [`TrimLeft`](/pkg/strings/#TrimLeft),
and [`TrimRight`](/pkg/strings/#TrimRight) are now allocation free and, especially for
small ASCII cutsets, up to 10 times faster.

The [`Title`](/pkg/strings/#Title) function is now deprecated. It doesn't
handle Unicode punctuation and language-specific capitalization rules, and is superseded by the
[golang.org/x/text/cases](https://golang.org/x/text/cases) package.

#### [sync](/pkg/sync/)

The new methods
[`Mutex.TryLock`](/pkg/sync#Mutex.TryLock),
[`RWMutex.TryLock`](/pkg/sync#RWMutex.TryLock), and
[`RWMutex.TryRLock`](/pkg/sync#RWMutex.TryRLock),
will acquire the lock if it is not currently held.

#### [syscall](/pkg/syscall/)

The new function [`SyscallN`](/pkg/syscall/?GOOS=windows#SyscallN)
has been introduced for Windows, allowing for calls with arbitrary number
of arguments. As a result,
[`Syscall`](/pkg/syscall/?GOOS=windows#Syscall),
[`Syscall6`](/pkg/syscall/?GOOS=windows#Syscall6),
[`Syscall9`](/pkg/syscall/?GOOS=windows#Syscall9),
[`Syscall12`](/pkg/syscall/?GOOS=windows#Syscall12),
[`Syscall15`](/pkg/syscall/?GOOS=windows#Syscall15), and
[`Syscall18`](/pkg/syscall/?GOOS=windows#Syscall18) are
deprecated in favor of [`SyscallN`](/pkg/syscall/?GOOS=windows#SyscallN).

[`SysProcAttr.Pdeathsig`](/pkg/syscall/?GOOS=freebsd#SysProcAttr.Pdeathsig)
is now supported in FreeBSD.

#### [syscall/js](/pkg/syscall/js/)

The `Wrapper` interface has been removed.

#### [testing](/pkg/testing/)

The precedence of `/` in the argument for `-run` and
`-bench` has been increased. `A/B|C/D` used to be
treated as `A/(B|C)/D` and is now treated as
`(A/B)|(C/D)`.

If the `-run` option does not select any tests, the
`-count` option is ignored. This could change the behavior of
existing tests in the unlikely case that a test changes the set of subtests
that are run each time the test function itself is run.

The new [`testing.F`](/pkg/testing#F) type
is used by the new [fuzzing support described
above](#fuzzing). Tests also now support the command line
options `-test.fuzz`, `-test.fuzztime`, and
`-test.fuzzminimizetime`.

#### [text/template](/pkg/text/template/)

Within a `range` pipeline the new
`{{break}}` command will end the loop early and the
new `{{continue}}` command will immediately start the
next loop iteration.

The `and` function no longer always evaluates all arguments; it
stops evaluating arguments after the first argument that evaluates to
false. Similarly, the `or` function now stops evaluating
arguments after the first argument that evaluates to true. This makes a
difference if any of the arguments is a function call.

#### [text/template/parse](/pkg/text/template/parse/)

The package supports the new
[text/template](/pkg/text/template/) and
[html/template](/pkg/html/template/)
`{{break}}` command via the new constant
[`NodeBreak`](/pkg/text/template/parse#NodeBreak)
and the new type
[`BreakNode`](/pkg/text/template/parse#BreakNode),
and similarly supports the new `{{continue}}` command
via the new constant
[`NodeContinue`](/pkg/text/template/parse#NodeContinue)
and the new type
[`ContinueNode`](/pkg/text/template/parse#ContinueNode).

#### [unicode/utf8](/pkg/unicode/utf8/)

The new [`AppendRune`](/pkg/unicode/utf8/#AppendRune) function appends the UTF-8
encoding of a `rune` to a `[]byte`.

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
