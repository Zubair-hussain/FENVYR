# Introduction to Go 1.11: Performance

As always, the changes are so general and varied that precise
statements about performance are difficult to make. Most programs
should run a bit faster, due to better generated code and
optimizations in the core library.

There were multiple performance changes to the `math/big`
package as well as many changes across the tree specific to `GOARCH=arm64`.

### Compiler toolchain

The compiler now optimizes map clearing operations of the form:

	for k := range m {
		delete(m, k)
	}

The compiler now optimizes slice extension of the form
`append(s,` `make([]T,` `n)...)`.

The compiler now performs significantly more aggressive bounds-check
and branch elimination. Notably, it now recognizes transitive
relations, so if `i`. Now such values are ignored, just
as an untyped `nil` value is (and always has been)
ignored.

#### [image/gif](/pkg/image/gif/)

Non-looping animated GIFs are now supported. They are denoted by having a
[`LoopCount`](/pkg/image/gif/#GIF.LoopCount) of -1.

#### [io/ioutil](/pkg/io/ioutil/)

The [`TempFile`](/pkg/io/ioutil/#TempFile)
function now supports specifying where the random characters in
the filename are placed. If the `prefix` argument
includes a "`*`", the random string replaces the
"`*`". For example, a `prefix` argument of "`myname.*.bat`" will
result in a random filename such as
"`myname.123456.bat`". If no "`*`" is
included the old behavior is retained, and the random digits are
appended to the end.

#### [math/big](/pkg/math/big/)

[`ModInverse`](/pkg/math/big/#Int.ModInverse) now returns nil when g and n are not relatively prime. The result was previously undefined.

#### [mime/multipart](/pkg/mime/multipart/)

The handling of form-data with missing/empty file names has been
restored to the behavior in Go 1.9: in the
[`Form`](/pkg/mime/multipart/#Form) for
the form-data part the value is available in
the `Value` field rather than the `File`
field. In Go releases 1.10 through 1.10.3 a form-data part with
a missing/empty file name and a non-empty "Content-Type" field
was stored in the `File` field. This change was a
mistake in 1.10 and has been reverted to the 1.9 behavior.

#### [mime/quotedprintable](/pkg/mime/quotedprintable/)

To support invalid input found in the wild, the package now
permits non-ASCII bytes but does not validate their encoding.

#### [net](/pkg/net/)

The new [`ListenConfig`](/pkg/net/#ListenConfig) type and the new
[`Dialer.Control`](/pkg/net/#Dialer.Control) field permit
setting socket options before accepting and creating connections, respectively.

The [`syscall.RawConn`](/pkg/syscall/#RawConn) `Read`
and `Write` methods now work correctly on Windows.

The `net` package now automatically uses the
[`splice` system call](https://man7.org/linux/man-pages/man2/splice.2.html)
on Linux when copying data between TCP connections in
[`TCPConn.ReadFrom`](/pkg/net/#TCPConn.ReadFrom), as called by
[`io.Copy`](/pkg/io/#Copy). The result is faster, more efficient TCP proxying.

The [`TCPConn.File`](/pkg/net/#TCPConn.File),
[`UDPConn.File`](/pkg/net/#UDPConn.File),
[`UnixConn.File`](/pkg/net/#UnixCOnn.File),
and [`IPConn.File`](/pkg/net/#IPConn.File)
methods no longer put the returned `*os.File` into
blocking mode.

#### [net/http](/pkg/net/http/)

The [`Transport`](/pkg/net/http/#Transport) type has a
new [`MaxConnsPerHost`](/pkg/net/http/#Transport.MaxConnsPerHost)
option that permits limiting the maximum number of connections
per host.

The [`Cookie`](/pkg/net/http/#Cookie) type has a new
[`SameSite`](/pkg/net/http/#Cookie.SameSite) field
(of new type also named
[`SameSite`](/pkg/net/http/#SameSite)) to represent the new cookie attribute recently supported by most browsers.
The `net/http`'s `Transport` does not use the `SameSite`
attribute itself, but the package supports parsing and serializing the
attribute for browsers to use.

It is no longer allowed to reuse a [`Server`](/pkg/net/http/#Server)
after a call to
[`Shutdown`](/pkg/net/http/#Server.Shutdown) or
[`Close`](/pkg/net/http/#Server.Close). It was never officially supported
in the past and had often surprising behavior. Now, all future calls to the server's `Serve`
methods will return errors after a shutdown or close.

The constant `StatusMisdirectedRequest` is now defined for HTTP status code 421.

The HTTP server will no longer cancel contexts or send on
[`CloseNotifier`](/pkg/net/http/#CloseNotifier)
channels upon receiving pipelined HTTP/1.1 requests. Browsers do
not use HTTP pipelining, but some clients (such as
Debian's `apt`) may be configured to do so.

[`ProxyFromEnvironment`](/pkg/net/http/#ProxyFromEnvironment), which is used by the
[`DefaultTransport`](/pkg/net/http/#DefaultTransport), now
supports CIDR notation and ports in the `NO_PROXY` environment variable.

#### [net/http/httputil](/pkg/net/http/httputil/)

The
[`ReverseProxy`](/pkg/net/http/httputil/#ReverseProxy)
has a new
[`ErrorHandler`](/pkg/net/http/httputil/#ReverseProxy.ErrorHandler)
option to permit changing how errors are handled.

The `ReverseProxy` now also passes
"`TE:` `trailers`" request headers
through to the backend, as required by the gRPC protocol.

#### [os](/pkg/os/)

The new [`UserCacheDir`](/pkg/os/#UserCacheDir) function
returns the default root directory to use for user-specific cached data.

The new [`ModeIrregular`](/pkg/os/#ModeIrregular)
is a [`FileMode`](/pkg/os/#FileMode) bit to represent
that a file is not a regular file, but nothing else is known about it, or that
it's not a socket, device, named pipe, symlink, or other file type for which
Go has a defined mode bit.

[`Symlink`](/pkg/os/#Symlink) now works
for unprivileged users on Windows 10 on machines with Developer
Mode enabled.

When a non-blocking descriptor is passed
to [`NewFile`](/pkg/os#NewFile), the
resulting `*File` will be kept in non-blocking
mode. This means that I/O for that `*File` will use
the runtime poller rather than a separate thread, and that
the [`SetDeadline`](/pkg/os/#File.SetDeadline)
methods will work.

#### [os/signal](/pkg/os/signal/)

The new [`Ignored`](/pkg/os/signal/#Ignored) function reports
whether a signal is currently ignored.

#### [os/user](/pkg/os/user/)

The `os/user` package can now be built in pure Go
mode using the build tag "`osusergo`",
independent of the use of the environment
variable `CGO_ENABLED=0`. Previously the only way to use
the package's pure Go implementation was to disable `cgo`
support across the entire program.

#### [runtime](/pkg/runtime/)

Setting the `GODEBUG=tracebackancestors=_N_`
environment variable now extends tracebacks with the stacks at
which goroutines were created, where _N_ limits the
number of ancestor goroutines to report.

#### [runtime/pprof](/pkg/runtime/pprof/)

This release adds a new "allocs" profile type that profiles
total number of bytes allocated since the program began
(including garbage-collected bytes). This is identical to the
existing "heap" profile viewed in `-alloc_space` mode.
Now `go test -memprofile=...` reports an "allocs" profile
instead of "heap" profile.

#### [sync](/pkg/sync/)

The mutex profile now includes reader/writer contention
for [`RWMutex`](/pkg/sync/#RWMutex).
Writer/writer contention was already included in the mutex
profile.

#### [syscall](/pkg/syscall/)

On Windows, several fields were changed from `uintptr` to a new
[`Pointer`](/pkg/syscall/?GOOS=windows&GOARCH=amd64#Pointer)
type to avoid problems with Go's garbage collector. The same change was made
to the [`golang.org/x/sys/windows`](https://godoc.org/golang.org/x/sys/windows)
package. For any code affected, users should first migrate away from the `syscall`
package to the `golang.org/x/sys/windows` package, and then change
to using the `Pointer`, while obeying the
[`unsafe.Pointer` conversion rules](/pkg/unsafe/#Pointer).

On Linux, the `flags` parameter to
[`Faccessat`](/pkg/syscall/?GOOS=linux&GOARCH=amd64#Faccessat)
is now implemented just as in glibc. In earlier Go releases the
flags parameter was ignored.

On Linux, the `flags` parameter to
[`Fchmodat`](/pkg/syscall/?GOOS=linux&GOARCH=amd64#Fchmodat)
is now validated. Linux's `fchmodat` doesn't support the `flags` parameter
so we now mimic glibc's behavior and return an error if it's non-zero.

#### [text/scanner](/pkg/text/scanner/)

The [`Scanner.Scan`](/pkg/text/scanner/#Scanner.Scan) method now returns
the [`RawString`](/pkg/text/scanner/#RawString) token
instead of [`String`](/pkg/text/scanner/#String)
for raw string literals.

#### [text/template](/pkg/text/template/)

Modifying template variables via assignments is now permitted via the `=` token:

	  {{ $v := "init" }}
	  {{ if true }}
	    {{ $v = "changed" }}
	  {{ end }}
	  v: {{ $v }} {}

In previous versions untyped `nil` values passed to
template functions were ignored. They are now passed as normal
arguments.

#### [time](/pkg/time/)

Parsing of timezones denoted by sign and offset is now
supported. In previous versions, numeric timezone names
(such as `+03`) were not considered valid, and only
three-letter abbreviations (such as `MST`) were accepted
when expecting a timezone name.

---
Source: The Go project, https://go.dev/doc/go1.11. Licence: BSD 3-Clause, text CC BY 4.0.
