# Introduction to Go 1.16: Standard library

### Embedded Files

The new [`embed`](/pkg/embed/) package
provides access to files embedded in the program during compilation
using the new [`//go:embed` directive](#embed).

### File Systems

The new [`io/fs`](/pkg/io/fs/) package
defines the [`fs.FS`](/pkg/io/fs/#FS) interface,
an abstraction for read-only trees of files.
The standard library packages have been adapted to make use
of the interface as appropriate.

On the producer side of the interface,
the new [`embed.FS`](/pkg/embed/#FS) type
implements `fs.FS`, as does
[`zip.Reader`](/pkg/archive/zip/#Reader).
The new [`os.DirFS`](/pkg/os/#DirFS) function
provides an implementation of `fs.FS` backed by a tree
of operating system files.

On the consumer side,
the new [`http.FS`](/pkg/net/http/#FS)
function converts an `fs.FS` to an
[`http.FileSystem`](/pkg/net/http/#FileSystem).
Also, the [`html/template`](/pkg/html/template/)
and [`text/template`](/pkg/text/template/)
packages’ [`ParseFS`](/pkg/html/template/#ParseFS)
functions and methods read templates from an `fs.FS`.

For testing code that implements `fs.FS`,
the new [`testing/fstest`](/pkg/testing/fstest/)
package provides a [`TestFS`](/pkg/testing/fstest/#TestFS)
function that checks for and reports common mistakes.
It also provides a simple in-memory file system implementation,
[`MapFS`](/pkg/testing/fstest/#MapFS),
which can be useful for testing code that accepts `fs.FS`
implementations.

### Deprecation of io/ioutil

The [`io/ioutil`](/pkg/io/ioutil/) package has
turned out to be a poorly defined and hard to understand collection
of things. All functionality provided by the package has been moved
to other packages. The `io/ioutil` package remains and
will continue to work as before, but we encourage new code to use
the new definitions in the [`io`](/pkg/io/) and
[`os`](/pkg/os/) packages.
Here is a list of the new locations of the names exported
by `io/ioutil`:

  - [`Discard`](/pkg/io/ioutil/#Discard)
    => [`io.Discard`](/pkg/io/#Discard)
  - [`NopCloser`](/pkg/io/ioutil/#NopCloser)
    => [`io.NopCloser`](/pkg/io/#NopCloser)
  - [`ReadAll`](/pkg/io/ioutil/#ReadAll)
    => [`io.ReadAll`](/pkg/io/#ReadAll)
  - [`ReadDir`](/pkg/io/ioutil/#ReadDir)
    => [`os.ReadDir`](/pkg/os/#ReadDir)
    (note: returns a slice of
    [`os.DirEntry`](/pkg/os/#DirEntry)
    rather than a slice of
    [`fs.FileInfo`](/pkg/io/fs/#FileInfo))
  - [`ReadFile`](/pkg/io/ioutil/#ReadFile)
    => [`os.ReadFile`](/pkg/os/#ReadFile)
  - [`TempDir`](/pkg/io/ioutil/#TempDir)
    => [`os.MkdirTemp`](/pkg/os/#MkdirTemp)
  - [`TempFile`](/pkg/io/ioutil/#TempFile)
    => [`os.CreateTemp`](/pkg/os/#CreateTemp)
  - [`WriteFile`](/pkg/io/ioutil/#WriteFile)
    => [`os.WriteFile`](/pkg/os/#WriteFile)

### Minor changes to the library

As always, there are various minor changes and updates to the library,
made with the Go 1 [promise of compatibility](/doc/go1compat)
in mind.

#### [archive/zip](/pkg/archive/zip/)

The new [`Reader.Open`](/pkg/archive/zip/#Reader.Open)
method implements the [`fs.FS`](/pkg/io/fs/#FS)
interface.

#### [crypto/dsa](/pkg/crypto/dsa/)

The [`crypto/dsa`](/pkg/crypto/dsa/) package is now deprecated.
See [issue #40337](/issue/40337).

#### [crypto/hmac](/pkg/crypto/hmac/)

[`New`](/pkg/crypto/hmac/#New) will now panic if
separate calls to the hash generation function fail to return new values.
Previously, the behavior was undefined and invalid outputs were sometimes
generated.

#### [crypto/tls](/pkg/crypto/tls/)

I/O operations on closing or closed TLS connections can now be detected
using the new [`net.ErrClosed`](/pkg/net/#ErrClosed)
error. A typical use would be `errors.Is(err, net.ErrClosed)`.

A default write deadline is now set in
[`Conn.Close`](/pkg/crypto/tls/#Conn.Close)
before sending the "close notify" alert, in order to prevent blocking
indefinitely.

Clients now return a handshake error if the server selects
[
an ALPN protocol](/pkg/crypto/tls/#ConnectionState.NegotiatedProtocol) that was not in
[
the list advertised by the client](/pkg/crypto/tls/#Config.NextProtos).

Servers will now prefer other available AEAD cipher suites (such as ChaCha20Poly1305)
over AES-GCM cipher suites if either the client or server doesn't have AES hardware
support, unless both [
`Config.PreferServerCipherSuites`](/pkg/crypto/tls/#Config.PreferServerCipherSuites)
and [`Config.CipherSuites`](/pkg/crypto/tls/#Config.CipherSuites)
are set. The client is assumed not to have AES hardware support if it does
not signal a preference for AES-GCM cipher suites.

[`Config.Clone`](/pkg/crypto/tls/#Config.Clone) now
returns nil if the receiver is nil, rather than panicking.

#### [crypto/x509](/pkg/crypto/x509/)

The `GODEBUG=x509ignoreCN=0` flag will be removed in Go 1.17.
It enables the legacy behavior of treating the `CommonName`
field on X.509 certificates as a host name when no Subject Alternative
Names are present.

[`ParseCertificate`](/pkg/crypto/x509/#ParseCertificate) and
[`CreateCertificate`](/pkg/crypto/x509/#CreateCertificate)
now enforce string encoding restrictions for the `DNSNames`,
`EmailAddresses`, and `URIs` fields. These fields
can only contain strings with characters within the ASCII range.

[`CreateCertificate`](/pkg/crypto/x509/#CreateCertificate)
now verifies the generated certificate's signature using the signer's
public key. If the signature is invalid, an error is returned, instead of
a malformed certificate.

DSA signature verification is no longer supported. Note that DSA signature
generation was never supported.
See [issue #40337](/issue/40337).

On Windows, [`Certificate.Verify`](/pkg/crypto/x509/#Certificate.Verify)
will now return all certificate chains that are built by the platform
certificate verifier, instead of just the highest ranked chain.

The new [`SystemRootsError.Unwrap`](/pkg/crypto/x509/#SystemRootsError.Unwrap)
method allows accessing the [`Err`](/pkg/crypto/x509/#SystemRootsError.Err)
field through the [`errors`](/pkg/errors) package functions.

On Unix systems, the `crypto/x509` package is now more
efficient in how it stores its copy of the system cert pool.
Programs that use only a small number of roots will use around a
half megabyte less memory.

#### [debug/elf](/pkg/debug/elf/)

More [`DT`](/pkg/debug/elf/#DT_NULL)
and [`PT`](/pkg/debug/elf/#PT_NULL)
constants have been added.

#### [encoding/asn1](/pkg/encoding/asn1)

[`Unmarshal`](/pkg/encoding/asn1/#Unmarshal) and
[`UnmarshalWithParams`](/pkg/encoding/asn1/#UnmarshalWithParams)
now return an error instead of panicking when the argument is not
a pointer or is nil. This change matches the behavior of other
encoding packages such as [`encoding/json`](/pkg/encoding/json).

#### [encoding/json](/pkg/encoding/json/)

The `json` struct field tags understood by
[`Marshal`](/pkg/encoding/json/#Marshal),
[`Unmarshal`](/pkg/encoding/json/#Unmarshal),
and related functionality now permit semicolon characters within
a JSON object name for a Go struct field.

#### [encoding/xml](/pkg/encoding/xml/)

The encoder has always taken care to avoid using namespace prefixes
beginning with `xml`, which are reserved by the XML
specification.
Now, following the specification more closely, that check is
case-insensitive, so that prefixes beginning
with `XML`, `XmL`, and so on are also
avoided.

#### [flag](/pkg/flag/)

The new [`Func`](/pkg/flag/#Func) function
allows registering a flag implemented by calling a function,
as a lighter-weight alternative to implementing the
[`Value`](/pkg/flag/#Value) interface.

#### [go/build](/pkg/go/build/)

The [`Package`](/pkg/go/build/#Package)
struct has new fields that report information
about `//go:embed` directives in the package:
[`EmbedPatterns`](/pkg/go/build/#Package.EmbedPatterns),
[`EmbedPatternPos`](/pkg/go/build/#Package.EmbedPatternPos),
[`TestEmbedPatterns`](/pkg/go/build/#Package.TestEmbedPatterns),
[`TestEmbedPatternPos`](/pkg/go/build/#Package.TestEmbedPatternPos),
[`XTestEmbedPatterns`](/pkg/go/build/#Package.XTestEmbedPatterns),
[`XTestEmbedPatternPos`](/pkg/go/build/#Package.XTestEmbedPatternPos).

The [`Package`](/pkg/go/build/#Package) field
[`IgnoredGoFiles`](/pkg/go/build/#Package.IgnoredGoFiles)
will no longer include files that start with "\_" or ".",
as those files are always ignored.
`IgnoredGoFiles` is for files ignored because of
build constraints.

The new [`Package`](/pkg/go/build/#Package)
field [`IgnoredOtherFiles`](/pkg/go/build/#Package.IgnoredOtherFiles)
has a list of non-Go files ignored because of build constraints.

#### [go/build/constraint](/pkg/go/build/constraint/)

The new
[`go/build/constraint`](/pkg/go/build/constraint/)
package parses build constraint lines, both the original
`// +build` syntax and the `//go:build`
syntax that will be introduced in Go 1.17.
This package exists so that tools built with Go 1.16 will be able
to process Go 1.17 source code.
See [https://golang.org/design/draft-gobuild](/design/draft-gobuild)
for details about the build constraint syntaxes and the planned
transition to the `//go:build` syntax.
Note that `//go:build` lines are **not** supported
in Go 1.16 and should not be introduced into Go programs yet.

#### [html/template](/pkg/html/template/)

The new [`template.ParseFS`](/pkg/html/template/#ParseFS)
function and [`template.Template.ParseFS`](/pkg/html/template/#Template.ParseFS)
method are like [`template.ParseGlob`](/pkg/html/template/#ParseGlob)
and [`template.Template.ParseGlob`](/pkg/html/template/#Template.ParseGlob),
but read the templates from an [`fs.FS`](/pkg/io/fs/#FS).

#### [io](/pkg/io/)

The package now defines a
[`ReadSeekCloser`](/pkg/io/#ReadSeekCloser) interface.

The package now defines
[`Discard`](/pkg/io/#Discard),
[`NopCloser`](/pkg/io/#NopCloser), and
[`ReadAll`](/pkg/io/#ReadAll),
to be used instead of the same names in the
[`io/ioutil`](/pkg/io/ioutil/) package.

#### [log](/pkg/log/)

The new [`Default`](/pkg/log/#Default) function
provides access to the default [`Logger`](/pkg/log/#Logger).

#### [log/syslog](/pkg/log/syslog/)

The [`Writer`](/pkg/log/syslog/#Writer)
now uses the local message format
(omitting the host name and using a shorter time stamp)
when logging to custom Unix domain sockets,
matching the format already used for the default log socket.

#### [mime/multipart](/pkg/mime/multipart/)

The [`Reader`](/pkg/mime/multipart/#Reader)'s
[`ReadForm`](/pkg/mime/multipart/#Reader.ReadForm)
method no longer rejects form data
when passed the maximum int64 value as a limit.

#### [net](/pkg/net/)

The case of I/O on a closed network connection, or I/O on a network
connection that is closed before any of the I/O completes, can now
be detected using the new [`ErrClosed`](/pkg/net/#ErrClosed)
error. A typical use would be `errors.Is(err, net.ErrClosed)`.
In earlier releases the only way to reliably detect this case was to
match the string returned by the `Error` method
with `"use of closed network connection"`.

In previous Go releases the default TCP listener backlog size on Linux systems,
set by `/proc/sys/net/core/somaxconn`, was limited to a maximum of `65535`.
On Linux kernel version 4.1 and above, the maximum is now `4294967295`.

On Linux, host name lookups no longer use DNS before checking
`/etc/hosts` when `/etc/nsswitch.conf`
is missing; this is common on musl-based systems and makes
Go programs match the behavior of C programs on those systems.

#### [net/http](/pkg/net/http/)

In the [`net/http`](/pkg/net/http/) package, the
behavior of [`StripPrefix`](/pkg/net/http/#StripPrefix)
has been changed to strip the prefix from the request URL's
`RawPath` field in addition to its `Path` field.
In past releases, only the `Path` field was trimmed, and so if the
request URL contained any escaped characters the URL would be modified to
have mismatched `Path` and `RawPath` fields.
In Go 1.16, `StripPrefix` trims both fields.
If there are escaped characters in the prefix part of the request URL the
handler serves a 404 instead of its previous behavior of invoking the
underlying handler with a mismatched `Path`/`RawPath` pair.

The [`net/http`](/pkg/net/http/) package now rejects HTTP range requests
of the form `"Range": "bytes=--N"` where `"-N"` is a negative suffix length, for
example `"Range": "bytes=--2"`. It now replies with a `416 "Range Not Satisfiable"` response.

Cookies set with [`SameSiteDefaultMode`](/pkg/net/http/#SameSiteDefaultMode)
now behave according to the current spec (no attribute is set) instead of
generating a SameSite key without a value.

The [`Client`](/pkg/net/http/#Client) now sends
an explicit `Content-Length:` `0`
header in `PATCH` requests with empty bodies,
matching the existing behavior of `POST` and `PUT`.

The [`ProxyFromEnvironment`](/pkg/net/http/#ProxyFromEnvironment)
function no longer returns the setting of the `HTTP_PROXY`
environment variable for `https://` URLs when
`HTTPS_PROXY` is unset.

The [`Transport`](/pkg/net/http/#Transport)
type has a new field
[`GetProxyConnectHeader`](/pkg/net/http/#Transport.GetProxyConnectHeader)
which may be set to a function that returns headers to send to a
proxy during a `CONNECT` request.
In effect `GetProxyConnectHeader` is a dynamic
version of the existing field
[`ProxyConnectHeader`](/pkg/net/http/#Transport.ProxyConnectHeader);
if `GetProxyConnectHeader` is not `nil`,
then `ProxyConnectHeader` is ignored.

The new [`http.FS`](/pkg/net/http/#FS)
function converts an [`fs.FS`](/pkg/io/fs/#FS)
to an [`http.FileSystem`](/pkg/net/http/#FileSystem).

#### [net/http/httputil](/pkg/net/http/httputil/)

[`ReverseProxy`](/pkg/net/http/httputil/#ReverseProxy)
now flushes buffered data more aggressively when proxying
streamed responses with unknown body lengths.

#### [net/smtp](/pkg/net/smtp/)

The [`Client`](/pkg/net/smtp/#Client)'s
[`Mail`](/pkg/net/smtp/#Client.Mail)
method now sends the `SMTPUTF8` directive to
servers that support it, signaling that addresses are encoded in UTF-8.

#### [os](/pkg/os/)

[`Process.Signal`](/pkg/os/#Process.Signal) now
returns [`ErrProcessDone`](/pkg/os/#ErrProcessDone)
instead of the unexported `errFinished` when the process has
already finished.

The package defines a new type
[`DirEntry`](/pkg/os/#DirEntry)
as an alias for [`fs.DirEntry`](/pkg/io/fs/#DirEntry).
The new [`ReadDir`](/pkg/os/#ReadDir)
function and the new
[`File.ReadDir`](/pkg/os/#File.ReadDir)
method can be used to read the contents of a directory into a
slice of [`DirEntry`](/pkg/os/#DirEntry).
The [`File.Readdir`](/pkg/os/#File.Readdir)
method (note the lower case `d` in `dir`)
still exists, returning a slice of
[`FileInfo`](/pkg/os/#FileInfo), but for
most programs it will be more efficient to switch to
[`File.ReadDir`](/pkg/os/#File.ReadDir).

The package now defines
[`CreateTemp`](/pkg/os/#CreateTemp),
[`MkdirTemp`](/pkg/os/#MkdirTemp),
[`ReadFile`](/pkg/os/#ReadFile), and
[`WriteFile`](/pkg/os/#WriteFile),
to be used instead of functions defined in the
[`io/ioutil`](/pkg/io/ioutil/) package.

The types [`FileInfo`](/pkg/os/#FileInfo),
[`FileMode`](/pkg/os/#FileMode), and
[`PathError`](/pkg/os/#PathError)
are now aliases for types of the same name in the
[`io/fs`](/pkg/io/fs/) package.
Function signatures in the [`os`](/pkg/os/)
package have been updated to refer to the names in the
[`io/fs`](/pkg/io/fs/) package.
This should not affect any existing code.

The new [`DirFS`](/pkg/os/#DirFS) function
provides an implementation of
[`fs.FS`](/pkg/io/fs/#FS) backed by a tree
of operating system files.

#### [os/signal](/pkg/os/signal/)

The new
[`NotifyContext`](/pkg/os/signal/#NotifyContext)
function allows creating contexts that are canceled upon arrival of
specific signals.

#### [path](/pkg/path/)

The [`Match`](/pkg/path/#Match) function now
returns an error if the unmatched part of the pattern has a
syntax error. Previously, the function returned early on a failed
match, and thus did not report any later syntax error in the
pattern.

#### [path/filepath](/pkg/path/filepath/)

The new function
[`WalkDir`](/pkg/path/filepath/#WalkDir)
is similar to
[`Walk`](/pkg/path/filepath/#Walk),
but is typically more efficient.
The function passed to `WalkDir` receives a
[`fs.DirEntry`](/pkg/io/fs/#DirEntry)
instead of a
[`fs.FileInfo`](/pkg/io/fs/#FileInfo).
(To clarify for those who recall the `Walk` function
as taking an [`os.FileInfo`](/pkg/os/#FileInfo),
`os.FileInfo` is now an alias for `fs.FileInfo`.)

The [`Match`](/pkg/path/filepath#Match) and
[`Glob`](/pkg/path/filepath#Glob) functions now
return an error if the unmatched part of the pattern has a
syntax error. Previously, the functions returned early on a failed
match, and thus did not report any later syntax error in the
pattern.

#### [reflect](/pkg/reflect/)

The Zero function has been optimized to avoid allocations. Code
which incorrectly compares the returned Value to another Value
using == or DeepEqual may get different results than those
obtained in previous Go versions. The documentation
for [`reflect.Value`](/pkg/reflect#Value)
describes how to compare two `Value`s correctly.

#### [runtime/debug](/pkg/runtime/debug/)

The [`runtime.Error`](/pkg/runtime#Error) values
used when `SetPanicOnFault` is enabled may now have an
`Addr` method. If that method exists, it returns the memory
address that triggered the fault.

#### [strconv](/pkg/strconv/)

[`ParseFloat`](/pkg/strconv/#ParseFloat) now uses
the [Eisel-Lemire
algorithm](https://nigeltao.github.io/blog/2020/eisel-lemire.html), improving performance by up to a factor of 2. This can
also speed up decoding textual formats like [`encoding/json`](/pkg/encoding/json/).

#### [syscall](/pkg/syscall/)

[`NewCallback`](/pkg/syscall/?GOOS=windows#NewCallback)
and
[`NewCallbackCDecl`](/pkg/syscall/?GOOS=windows#NewCallbackCDecl)
now correctly support callback functions with multiple
sub-`uintptr`-sized arguments in a row. This may
require changing uses of these functions to eliminate manual
padding between small arguments.

[`SysProcAttr`](/pkg/syscall/?GOOS=windows#SysProcAttr) on Windows has a new `NoInheritHandles` field that disables inheriting handles when creating a new process.

[`DLLError`](/pkg/syscall/?GOOS=windows#DLLError) on Windows now has an `Unwrap` method for unwrapping its underlying error.

On Linux,
[`Setgid`](/pkg/syscall/#Setgid),
[`Setuid`](/pkg/syscall/#Setuid),
and related calls are now implemented.
Previously, they returned an `syscall.EOPNOTSUPP` error.

On Linux, the new functions
[`AllThreadsSyscall`](/pkg/syscall/#AllThreadsSyscall)
and [`AllThreadsSyscall6`](/pkg/syscall/#AllThreadsSyscall6)
may be used to make a system call on all Go threads in the process.
These functions may only be used by programs that do not use cgo;
if a program uses cgo, they will always return
[`syscall.ENOTSUP`](/pkg/syscall/#ENOTSUP).

#### [testing/iotest](/pkg/testing/iotest/)

The new
[`ErrReader`](/pkg/testing/iotest/#ErrReader)
function returns an
[`io.Reader`](/pkg/io/#Reader) that always
returns an error.

The new
[`TestReader`](/pkg/testing/iotest/#TestReader)
function tests that an [`io.Reader`](/pkg/io/#Reader)
behaves correctly.

#### [text/template](/pkg/text/template/)

Newlines characters are now allowed inside action delimiters,
permitting actions to span multiple lines.

The new [`template.ParseFS`](/pkg/text/template/#ParseFS)
function and [`template.Template.ParseFS`](/pkg/text/template/#Template.ParseFS)
method are like [`template.ParseGlob`](/pkg/text/template/#ParseGlob)
and [`template.Template.ParseGlob`](/pkg/text/template/#Template.ParseGlob),
but read the templates from an [`fs.FS`](/pkg/io/fs/#FS).

#### [text/template/parse](/pkg/text/template/parse/)

A new [`CommentNode`](/pkg/text/template/parse/#CommentNode)
was added to the parse tree. The [`Mode`](/pkg/text/template/parse/#Mode)
field in the `parse.Tree` enables access to it.

#### [time/tzdata](/pkg/time/tzdata/)

The slim timezone data format is now used for the timezone database in
`$GOROOT/lib/time/zoneinfo.zip` and the embedded copy in this
package. This reduces the size of the timezone database by about 350 KB.

#### [unicode](/pkg/unicode/)

The [`unicode`](/pkg/unicode/) package and associated
support throughout the system has been upgraded from Unicode 12.0.0 to
[Unicode 13.0.0](https://www.unicode.org/versions/Unicode13.0.0/),
which adds 5,930 new characters, including four new scripts, and 55 new emoji.
Unicode 13.0.0 also designates plane 3 (U+30000-U+3FFFF) as the tertiary
ideographic plane.

---
Source: The Go project, https://go.dev/doc/go1.16. Licence: BSD 3-Clause, text CC BY 4.0.
