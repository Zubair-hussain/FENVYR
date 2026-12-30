# Introduction to Go 1.12: Standard library

### TLS 1.3

Go 1.12 adds opt-in support for TLS 1.3 in the `crypto/tls` package as
specified by [RFC 8446](https://www.rfc-editor.org/info/rfc8446). It can
be enabled by adding the value `tls13=1` to the `GODEBUG`
environment variable. It will be enabled by default in Go 1.13.

To negotiate TLS 1.3, make sure you do not set an explicit `MaxVersion` in
[`Config`](/pkg/crypto/tls/#Config) and run your program with
the environment variable `GODEBUG=tls13=1` set.

All TLS 1.2 features except `TLSUnique` in
[`ConnectionState`](/pkg/crypto/tls/#ConnectionState)
and renegotiation are available in TLS 1.3 and provide equivalent or
better security and performance. Note that even though TLS 1.3 is backwards
compatible with previous versions, certain legacy systems might not work
correctly when attempting to negotiate it. RSA certificate keys too small
to be secure (including 512-bit keys) will not work with TLS 1.3.

TLS 1.3 cipher suites are not configurable. All supported cipher suites are
safe, and if `PreferServerCipherSuites` is set in
[`Config`](/pkg/crypto/tls/#Config) the preference order
is based on the available hardware.

Early data (also called "0-RTT mode") is not currently supported as a
client or server. Additionally, a Go 1.12 server does not support skipping
unexpected early data if a client sends it. Since TLS 1.3 0-RTT mode
involves clients keeping state regarding which servers support 0-RTT,
a Go 1.12 server cannot be part of a load-balancing pool where some other
servers do support 0-RTT. If switching a domain from a server that supported
0-RTT to a Go 1.12 server, 0-RTT would have to be disabled for at least the
lifetime of the issued session tickets before the switch to ensure
uninterrupted operation.

In TLS 1.3 the client is the last one to speak in the handshake, so if it causes
an error to occur on the server, it will be returned on the client by the first
[`Read`](/pkg/crypto/tls/#Conn.Read), not by
[`Handshake`](/pkg/crypto/tls/#Conn.Handshake). For
example, that will be the case if the server rejects the client certificate.
Similarly, session tickets are now post-handshake messages, so are only
received by the client upon its first
[`Read`](/pkg/crypto/tls/#Conn.Read).

### Minor changes to the library

As always, there are various minor changes and updates to the library,
made with the Go 1 [promise of compatibility](/doc/go1compat)
in mind.

#### [bufio](/pkg/bufio/)

`Reader`'s [`UnreadRune`](/pkg/bufio/#Reader.UnreadRune) and
[`UnreadByte`](/pkg/bufio/#Reader.UnreadByte) methods will now return an error
if they are called after [`Peek`](/pkg/bufio/#Reader.Peek).

#### [bytes](/pkg/bytes/)

The new function [`ReplaceAll`](/pkg/bytes/#ReplaceAll) returns a copy of
a byte slice with all non-overlapping instances of a value replaced by another.

A pointer to a zero-value [`Reader`](/pkg/bytes/#Reader) is now
functionally equivalent to [`NewReader`](/pkg/bytes/#NewReader)`(nil)`.
Prior to Go 1.12, the former could not be used as a substitute for the latter in all cases.

#### [crypto/rand](/pkg/crypto/rand/)

A warning will now be printed to standard error the first time
`Reader.Read` is blocked for more than 60 seconds waiting
to read entropy from the kernel.

On FreeBSD, `Reader` now uses the `getrandom`
system call if available, `/dev/urandom` otherwise.

#### [crypto/rc4](/pkg/crypto/rc4/)

This release removes the assembly implementations, leaving only
the pure Go version. The Go compiler generates code that is
either slightly better or slightly worse, depending on the exact
CPU. RC4 is insecure and should only be used for compatibility
with legacy systems.

#### [crypto/tls](/pkg/crypto/tls/)

If a client sends an initial message that does not look like TLS, the server
will no longer reply with an alert, and it will expose the underlying
`net.Conn` in the new field `Conn` of
[`RecordHeaderError`](/pkg/crypto/tls/#RecordHeaderError).

#### [database/sql](/pkg/database/sql/)

A query cursor can now be obtained by passing a
[`*Rows`](/pkg/database/sql/#Rows)
value to the [`Row.Scan`](/pkg/database/sql/#Row.Scan) method.

#### [expvar](/pkg/expvar/)

The new [`Delete`](/pkg/expvar/#Map.Delete) method allows
for deletion of key/value pairs from a [`Map`](/pkg/expvar/#Map).

#### [fmt](/pkg/fmt/)

Maps are now printed in key-sorted order to ease testing. The ordering rules are:

  - When applicable, nil compares low
  - ints, floats, and strings order by <
  - NaN compares less than non-NaN floats
  - bool compares false before true
  - Complex compares real, then imaginary
  - Pointers compare by machine address
  - Channel values compare by machine address
  - Structs compare each field in turn
  - Arrays compare each element in turn
  - Interface values compare first by `reflect.Type` describing the concrete type
    and then by concrete value as described in the previous rules.

When printing maps, non-reflexive key values like `NaN` were previously
displayed as ``. As of this release, the correct values are printed.

#### [go/doc](/pkg/go/doc/)

To address some outstanding issues in [`cmd/doc`](/cmd/doc/),
this package has a new [`Mode`](/pkg/go/doc/#Mode) bit,
`PreserveAST`, which controls whether AST data is cleared.

#### [go/token](/pkg/go/token/)

The [`File`](/pkg/go/token#File) type has a new
[`LineStart`](/pkg/go/token#File.LineStart) field,
which returns the position of the start of a given line. This is especially useful
in programs that occasionally handle non-Go files, such as assembly, but wish to use
the `token.Pos` mechanism to identify file positions.

#### [image](/pkg/image/)

The [`RegisterFormat`](/pkg/image/#RegisterFormat) function is now safe for concurrent use.

#### [image/png](/pkg/image/png/)

Paletted images with fewer than 16 colors now encode to smaller outputs.

#### [io](/pkg/io/)

The new [`StringWriter`](/pkg/io#StringWriter) interface wraps the
[`WriteString`](/pkg/io/#WriteString) function.

#### [math](/pkg/math/)

The functions
[`Sin`](/pkg/math/#Sin),
[`Cos`](/pkg/math/#Cos),
[`Tan`](/pkg/math/#Tan),
and [`Sincos`](/pkg/math/#Sincos) now
apply Payne-Hanek range reduction to huge arguments. This
produces more accurate answers, but they will not be bit-for-bit
identical with the results in earlier releases.

#### [math/bits](/pkg/math/bits/)

New extended precision operations [`Add`](/pkg/math/bits/#Add), [`Sub`](/pkg/math/bits/#Sub), [`Mul`](/pkg/math/bits/#Mul), and [`Div`](/pkg/math/bits/#Div) are available in `uint`, `uint32`, and `uint64` versions.

#### [net](/pkg/net/)

The
[`Dialer.DualStack`](/pkg/net/#Dialer.DualStack) setting is now ignored and deprecated;
RFC 6555 Fast Fallback ("Happy Eyeballs") is now enabled by default. To disable, set
[`Dialer.FallbackDelay`](/pkg/net/#Dialer.FallbackDelay) to a negative value.

Similarly, TCP keep-alives are now enabled by default if
[`Dialer.KeepAlive`](/pkg/net/#Dialer.KeepAlive) is zero.
To disable, set it to a negative value.

On Linux, the [`splice` system call](https://man7.org/linux/man-pages/man2/splice.2.html) is now used when copying from a
[`UnixConn`](/pkg/net/#UnixConn) to a
[`TCPConn`](/pkg/net/#TCPConn).

#### [net/http](/pkg/net/http/)

The HTTP server now rejects misdirected HTTP requests to HTTPS servers with a plaintext "400 Bad Request" response.

The new [`Client.CloseIdleConnections`](/pkg/net/http/#Client.CloseIdleConnections)
method calls the `Client`'s underlying `Transport`'s `CloseIdleConnections`
if it has one.

The [`Transport`](/pkg/net/http/#Transport) no longer rejects HTTP responses which declare
HTTP Trailers but don't use chunked encoding. Instead, the declared trailers are now just ignored.

The [`Transport`](/pkg/net/http/#Transport) no longer handles `MAX_CONCURRENT_STREAMS` values
advertised from HTTP/2 servers as strictly as it did during Go 1.10 and Go 1.11. The default behavior is now back
to how it was in Go 1.9: each connection to a server can have up to `MAX_CONCURRENT_STREAMS` requests
active and then new TCP connections are created as needed. In Go 1.10 and Go 1.11 the `http2` package
would block and wait for requests to finish instead of creating new connections.
To get the stricter behavior back, import the
[`golang.org/x/net/http2`](https://godoc.org/golang.org/x/net/http2) package
directly and set
[`Transport.StrictMaxConcurrentStreams`](https://godoc.org/golang.org/x/net/http2#Transport.StrictMaxConcurrentStreams) to
`true`.

#### [net/url](/pkg/net/url/)

[`Parse`](/pkg/net/url/#Parse),
[`ParseRequestURI`](/pkg/net/url/#ParseRequestURI),
and
[`URL.Parse`](/pkg/net/url/#URL.Parse)
now return an
error for URLs containing ASCII control characters, which includes NULL,
tab, and newlines.

#### [net/http/httputil](/pkg/net/http/httputil/)

The [`ReverseProxy`](/pkg/net/http/httputil/#ReverseProxy) now automatically
proxies WebSocket requests.

#### [os](/pkg/os/)

The new [`ProcessState.ExitCode`](/pkg/os/#ProcessState.ExitCode) method
returns the process's exit code.

`ModeCharDevice` has been added to the `ModeType` bitmask, allowing for
`ModeDevice | ModeCharDevice` to be recovered when masking a
[`FileMode`](/pkg/os/#FileMode) with `ModeType`.

The new function [`UserHomeDir`](/pkg/os/#UserHomeDir) returns the
current user's home directory.

[`RemoveAll`](/pkg/os/#RemoveAll) now supports paths longer than 4096 characters
on most Unix systems.

[`File.Sync`](/pkg/os/#File.Sync) now uses `F_FULLFSYNC` on macOS
to correctly flush the file contents to permanent storage.
This may cause the method to run more slowly than in previous releases.

[`File`](/pkg/os/#File) now supports
a [`SyscallConn`](/pkg/os/#File.SyscallConn)
method returning
a [`syscall.RawConn`](/pkg/syscall/#RawConn)
interface value. This may be used to invoke system-specific
operations on the underlying file descriptor.

#### [path/filepath](/pkg/path/filepath/)

The [`IsAbs`](/pkg/path/filepath/#IsAbs) function now returns true when passed
a reserved filename on Windows such as `NUL`.
[List of reserved names.](https://docs.microsoft.com/en-us/windows/desktop/fileio/naming-a-file#naming-conventions)

#### [reflect](/pkg/reflect/)

A new [`MapIter`](/pkg/reflect#MapIter) type is
an iterator for ranging over a map. This type is exposed through the
[`Value`](/pkg/reflect#Value) type's new
[`MapRange`](/pkg/reflect#Value.MapRange) method.
This follows the same iteration semantics as a range statement, with `Next`
to advance the iterator, and `Key`/`Value` to access each entry.

#### [regexp](/pkg/regexp/)

[`Copy`](/pkg/regexp/#Regexp.Copy) is no longer necessary
to avoid lock contention, so it has been given a partial deprecation comment.
[`Copy`](/pkg/regexp/#Regexp.Copy)
may still be appropriate if the reason for its use is to make two copies with
different [`Longest`](/pkg/regexp/#Regexp.Longest) settings.

#### [runtime/debug](/pkg/runtime/debug/)

A new [`BuildInfo`](/pkg/runtime/debug/#BuildInfo) type
exposes the build information read from the running binary, available only in
binaries built with module support. This includes the main package path, main
module information, and the module dependencies. This type is given through the
[`ReadBuildInfo`](/pkg/runtime/debug/#ReadBuildInfo) function
on [`BuildInfo`](/pkg/runtime/debug/#BuildInfo).

#### [strings](/pkg/strings/)

The new function [`ReplaceAll`](/pkg/strings/#ReplaceAll) returns a copy of
a string with all non-overlapping instances of a value replaced by another.

A pointer to a zero-value [`Reader`](/pkg/strings/#Reader) is now
functionally equivalent to [`NewReader`](/pkg/strings/#NewReader)`(nil)`.
Prior to Go 1.12, the former could not be used as a substitute for the latter in all cases.

The new [`Builder.Cap`](/pkg/strings/#Builder.Cap) method returns the capacity of the builder's underlying byte slice.

The character mapping functions [`Map`](/pkg/strings/#Map),
[`Title`](/pkg/strings/#Title),
[`ToLower`](/pkg/strings/#ToLower),
[`ToLowerSpecial`](/pkg/strings/#ToLowerSpecial),
[`ToTitle`](/pkg/strings/#ToTitle),
[`ToTitleSpecial`](/pkg/strings/#ToTitleSpecial),
[`ToUpper`](/pkg/strings/#ToUpper), and
[`ToUpperSpecial`](/pkg/strings/#ToUpperSpecial)
now always guarantee to return valid UTF-8. In earlier releases, if the input was invalid UTF-8 but no character replacements
needed to be applied, these routines incorrectly returned the invalid UTF-8 unmodified.

#### [syscall](/pkg/syscall/)

64-bit inodes are now supported on FreeBSD 12. Some types have been adjusted accordingly.

The Unix socket
([`AF_UNIX`](https://blogs.msdn.microsoft.com/commandline/2017/12/19/af_unix-comes-to-windows/))
address family is now supported for compatible versions of Windows.

The new function [`Syscall18`](/pkg/syscall/?GOOS=windows&GOARCH=amd64#Syscall18)
has been introduced for Windows, allowing for calls with up to 18 arguments.

#### [syscall/js](/pkg/syscall/js/)

The `Callback` type and `NewCallback` function have been renamed;
they are now called
[`Func`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#Func) and
[`FuncOf`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#FuncOf), respectively.
This is a breaking change, but WebAssembly support is still experimental
and not yet subject to the
[Go 1 compatibility promise](/doc/go1compat). Any code using the
old names will need to be updated.

If a type implements the new
[`Wrapper`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#Wrapper)
interface,
[`ValueOf`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#ValueOf)
will use it to return the JavaScript value for that type.

The meaning of the zero
[`Value`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#Value)
has changed. It now represents the JavaScript `undefined` value
instead of the number zero.
This is a breaking change, but WebAssembly support is still experimental
and not yet subject to the
[Go 1 compatibility promise](/doc/go1compat). Any code relying on
the zero [`Value`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#Value)
to mean the number zero will need to be updated.

The new
[`Value.Truthy`](/pkg/syscall/js/?GOOS=js&GOARCH=wasm#Value.Truthy)
method reports the
[JavaScript "truthiness"](https://developer.mozilla.org/en-US/docs/Glossary/Truthy)
of a given value.

#### [testing](/pkg/testing/)

The [`-benchtime`](/cmd/go/#hdr-Testing_flags) flag now supports setting an explicit iteration count instead of a time when the value ends with an "`x`". For example, `-benchtime=100x` runs the benchmark 100 times.

#### [text/template](/pkg/text/template/)

When executing a template, long context values are no longer truncated in errors.

`executing "tmpl" at <.very.deep.context.v...>: map has no entry for key "notpresent"`

is now

`executing "tmpl" at <.very.deep.context.value.notpresent>: map has no entry for key "notpresent"`

If a user-defined function called by a template panics, the
panic is now caught and returned as an error by
the `Execute` or `ExecuteTemplate` method.

#### [time](/pkg/time/)

The time zone database in `$GOROOT/lib/time/zoneinfo.zip`
has been updated to version 2018i. Note that this ZIP file is
only used if a time zone database is not provided by the operating
system.

#### [unsafe](/pkg/unsafe/)

It is invalid to convert a nil `unsafe.Pointer` to `uintptr` and back with arithmetic.
(This was already invalid, but will now cause the compiler to misbehave.)

---
Source: The Go project, https://go.dev/doc/go1.12. Licence: BSD 3-Clause, text CC BY 4.0.
