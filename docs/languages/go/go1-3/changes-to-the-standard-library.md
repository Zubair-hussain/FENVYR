# Introduction to Go 1.3: Changes to the standard library

### New packages

A new package [`debug/plan9obj`](/pkg/debug/plan9obj/) was added to the standard library.
It implements access to Plan 9 [a.out](https://9p.io/magic/man2html/6/a.out) object files.

### Major changes to the library

A previous bug in [`crypto/tls`](/pkg/crypto/tls/)
made it possible to skip verification in TLS inadvertently.
In Go 1.3, the bug is fixed: one must specify either ServerName or
InsecureSkipVerify, and if ServerName is specified it is enforced.
This may break existing code that incorrectly depended on insecure
behavior.

There is an important new type added to the standard library: [`sync.Pool`](/pkg/sync/#Pool).
It provides an efficient mechanism for implementing certain types of caches whose memory
can be reclaimed automatically by the system.

The [`testing`](/pkg/testing/) package's benchmarking helper,
[`B`](/pkg/testing/#B), now has a
[`RunParallel`](/pkg/testing/#B.RunParallel) method
to make it easier to run benchmarks that exercise multiple CPUs.

_Updating_: The crypto/tls fix may break existing code, but such
code was erroneous and should be updated.

### Minor changes to the library

The following list summarizes a number of minor changes to the library, mostly additions.
See the relevant package documentation for more information about each change.

  - In the [`crypto/tls`](/pkg/crypto/tls/) package,
    a new [`DialWithDialer`](/pkg/crypto/tls/#DialWithDialer)
    function lets one establish a TLS connection using an existing dialer, making it easier
    to control dial options such as timeouts.
    The package also now reports the TLS version used by the connection in the
    [`ConnectionState`](/pkg/crypto/tls/#ConnectionState)
    struct.
  - The [`CreateCertificate`](/pkg/crypto/x509/#CreateCertificate)
    function of the [`crypto/tls`](/pkg/crypto/tls/) package
    now supports parsing (and elsewhere, serialization) of PKCS #10 certificate
    signature requests.
  - The formatted print functions of the `fmt` package now define `%F`
    as a synonym for `%f` when printing floating-point values.
  - The [`math/big`](/pkg/math/big/) package's
    [`Int`](/pkg/math/big/#Int) and
    [`Rat`](/pkg/math/big/#Rat) types
    now implement
    [`encoding.TextMarshaler`](/pkg/encoding/#TextMarshaler) and
    [`encoding.TextUnmarshaler`](/pkg/encoding/#TextUnmarshaler).
  - The complex power function, [`Pow`](/pkg/math/cmplx/#Pow),
    now specifies the behavior when the first argument is zero.
    It was undefined before.
    The details are in the [documentation for the function](/pkg/math/cmplx/#Pow).
  - The [`net/http`](/pkg/net/http/) package now exposes the
    properties of a TLS connection used to make a client request in the new
    [`Response.TLS`](/pkg/net/http/#Response) field.
  - The [`net/http`](/pkg/net/http/) package now
    allows setting an optional server error logger
    with [`Server.ErrorLog`](/pkg/net/http/#Server).
    The default is still that all errors go to stderr.
  - The [`net/http`](/pkg/net/http/) package now
    supports disabling HTTP keep-alive connections on the server
    with [`Server.SetKeepAlivesEnabled`](/pkg/net/http/#Server.SetKeepAlivesEnabled).
    The default continues to be that the server does keep-alive (reuses
    connections for multiple requests) by default.
    Only resource-constrained servers or those in the process of graceful
    shutdown will want to disable them.
  - The [`net/http`](/pkg/net/http/) package adds an optional
    [`Transport.TLSHandshakeTimeout`](/pkg/net/http/#Transport)
    setting to cap the amount of time HTTP client requests will wait for
    TLS handshakes to complete.
    It's now also set by default
    on [`DefaultTransport`](/pkg/net/http#DefaultTransport).
  - The [`net/http`](/pkg/net/http/) package's
    [`DefaultTransport`](/pkg/net/http/#DefaultTransport),
    used by the HTTP client code, now
    enables [TCP
    keep-alives](https://en.wikipedia.org/wiki/Keepalive#TCP_keepalive) by default.
    Other [`Transport`](/pkg/net/http/#Transport)
    values with a nil `Dial` field continue to function the same
    as before: no TCP keep-alives are used.
  - The [`net/http`](/pkg/net/http/) package
    now enables [TCP
    keep-alives](https://en.wikipedia.org/wiki/Keepalive#TCP_keepalive) for incoming server requests when
    [`ListenAndServe`](/pkg/net/http/#ListenAndServe)
    or
    [`ListenAndServeTLS`](/pkg/net/http/#ListenAndServeTLS)
    are used.
    When a server is started otherwise, TCP keep-alives are not enabled.
  - The [`net/http`](/pkg/net/http/) package now
    provides an
    optional [`Server.ConnState`](/pkg/net/http/#Server)
    callback to hook various phases of a server connection's lifecycle
    (see [`ConnState`](/pkg/net/http/#ConnState)).
    This can be used to implement rate limiting or graceful shutdown.
  - The [`net/http`](/pkg/net/http/) package's HTTP
    client now has an
    optional [`Client.Timeout`](/pkg/net/http/#Client)
    field to specify an end-to-end timeout on requests made using the
    client.
  - The [`net/http`](/pkg/net/http/) package's
    [`Request.ParseMultipartForm`](/pkg/net/http/#Request.ParseMultipartForm)
    method will now return an error if the body's `Content-Type`
    is not `multipart/form-data`.
    Prior to Go 1.3 it would silently fail and return `nil`.
    Code that relies on the previous behavior should be updated.
  - In the [`net`](/pkg/net/) package,
    the [`Dialer`](/pkg/net/#Dialer) struct now
    has a `KeepAlive` option to specify a keep-alive period for the connection.
  - The [`net/http`](/pkg/net/http/) package's
    [`Transport`](/pkg/net/http/#Transport)
    now closes [`Request.Body`](/pkg/net/http/#Request)
    consistently, even on error.
  - The [`os/exec`](/pkg/os/exec/) package now implements
    what the documentation has always said with regard to relative paths for the binary.
    In particular, it only calls [`LookPath`](/pkg/os/exec/#LookPath)
    when the binary's file name contains no path separators.
  - The [`SetMapIndex`](/pkg/reflect/#Value.SetMapIndex)
    function in the [`reflect`](/pkg/reflect/) package
    no longer panics when deleting from a `nil` map.
  - If the main goroutine calls
    [`runtime.Goexit`](/pkg/runtime/#Goexit)
    and all other goroutines finish execution, the program now always crashes,
    reporting a detected deadlock.
    Earlier versions of Go handled this situation inconsistently: most instances
    were reported as deadlocks, but some trivial cases exited cleanly instead.
  - The runtime/debug package now has a new function
    [`debug.WriteHeapDump`](/pkg/runtime/debug/#WriteHeapDump)
    that writes out a description of the heap.
  - The [`CanBackquote`](/pkg/strconv/#CanBackquote)
    function in the [`strconv`](/pkg/strconv/) package
    now considers the `DEL` character, `U+007F`, to be
    non-printing.
  - The [`syscall`](/pkg/syscall/) package now provides
    [`SendmsgN`](/pkg/syscall/#SendmsgN)
    as an alternate version of
    [`Sendmsg`](/pkg/syscall/#Sendmsg)
    that returns the number of bytes written.
  - On Windows, the [`syscall`](/pkg/syscall/) package now
    supports the cdecl calling convention through the addition of a new function
    [`NewCallbackCDecl`](/pkg/syscall/#NewCallbackCDecl)
    alongside the existing function
    [`NewCallback`](/pkg/syscall/#NewCallback).
  - The [`testing`](/pkg/testing/) package now
    diagnoses tests that call `panic(nil)`, which are almost always erroneous.
    Also, tests now write profiles (if invoked with profiling flags) even on failure.
  - The [`unicode`](/pkg/unicode/) package and associated
    support throughout the system has been upgraded from
    Unicode 6.2.0 to [Unicode 6.3.0](https://www.unicode.org/versions/Unicode6.3.0/).

---
Source: The Go project, https://go.dev/doc/go1.3. Licence: BSD 3-Clause, text CC BY 4.0.
