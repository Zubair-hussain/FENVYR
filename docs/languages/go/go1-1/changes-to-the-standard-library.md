# Introduction to Go 1.1: Changes to the standard library

### bufio.Scanner

The various routines to scan textual input in the
[`bufio`](/pkg/bufio/)
package,
[`ReadBytes`](/pkg/bufio/#Reader.ReadBytes),
[`ReadString`](/pkg/bufio/#Reader.ReadString)
and particularly
[`ReadLine`](/pkg/bufio/#Reader.ReadLine),
are needlessly complex to use for simple purposes.
In Go 1.1, a new type,
[`Scanner`](/pkg/bufio/#Scanner),
has been added to make it easier to do simple tasks such as
read the input as a sequence of lines or space-delimited words.
It simplifies the problem by terminating the scan on problematic
input such as pathologically long lines, and having a simple
default: line-oriented input, with each line stripped of its terminator.
Here is code to reproduce the input a line at a time:

	scanner := bufio.NewScanner(os.Stdin)
	for scanner.Scan() {
	    fmt.Println(scanner.Text()) // Println will add back the final '\n'
	}
	if err := scanner.Err(); err != nil {
	    fmt.Fprintln(os.Stderr, "reading standard input:", err)
	}

Scanning behavior can be adjusted through a function to control subdividing the input
(see the documentation for [`SplitFunc`](/pkg/bufio/#SplitFunc)),
but for tough problems or the need to continue past errors, the older interface
may still be required.

### net

The protocol-specific resolvers in the [`net`](/pkg/net/) package were formerly
lax about the network name passed in.
Although the documentation was clear
that the only valid networks for
[`ResolveTCPAddr`](/pkg/net/#ResolveTCPAddr)
are `"tcp"`,
`"tcp4"`, and `"tcp6"`, the Go 1.0 implementation silently accepted any string.
The Go 1.1 implementation returns an error if the network is not one of those strings.
The same is true of the other protocol-specific resolvers [`ResolveIPAddr`](/pkg/net/#ResolveIPAddr),
[`ResolveUDPAddr`](/pkg/net/#ResolveUDPAddr), and
[`ResolveUnixAddr`](/pkg/net/#ResolveUnixAddr).

The previous implementation of
[`ListenUnixgram`](/pkg/net/#ListenUnixgram)
returned a
[`UDPConn`](/pkg/net/#UDPConn) as
a representation of the connection endpoint.
The Go 1.1 implementation instead returns a
[`UnixConn`](/pkg/net/#UnixConn)
to allow reading and writing
with its
[`ReadFrom`](/pkg/net/#UnixConn.ReadFrom)
and
[`WriteTo`](/pkg/net/#UnixConn.WriteTo)
methods.

The data structures
[`IPAddr`](/pkg/net/#IPAddr),
[`TCPAddr`](/pkg/net/#TCPAddr), and
[`UDPAddr`](/pkg/net/#UDPAddr)
add a new string field called `Zone`.
Code using untagged composite literals (e.g. `net.TCPAddr{ip, port}`)
instead of tagged literals (`net.TCPAddr{IP: ip, Port: port}`)
will break due to the new field.
The Go 1 compatibility rules allow this change: client code must use tagged literals to avoid such breakages.

_Updating_:
To correct breakage caused by the new struct field,
`go fix` will rewrite code to add tags for these types.
More generally, `go vet` will identify composite literals that
should be revised to use field tags.

### reflect

The [`reflect`](/pkg/reflect/) package has several significant additions.

It is now possible to run a "select" statement using
the `reflect` package; see the description of
[`Select`](/pkg/reflect/#Select)
and
[`SelectCase`](/pkg/reflect/#SelectCase)
for details.

The new method
[`Value.Convert`](/pkg/reflect/#Value.Convert)
(or
[`Type.ConvertibleTo`](/pkg/reflect/#Type))
provides functionality to execute a Go conversion or type assertion operation
on a
[`Value`](/pkg/reflect/#Value)
(or test for its possibility).

The new function
[`MakeFunc`](/pkg/reflect/#MakeFunc)
creates a wrapper function to make it easier to call a function with existing
[`Values`](/pkg/reflect/#Value),
doing the standard Go conversions among the arguments, for instance
to pass an actual `int` to a formal `interface{}`.

Finally, the new functions
[`ChanOf`](/pkg/reflect/#ChanOf),
[`MapOf`](/pkg/reflect/#MapOf)
and
[`SliceOf`](/pkg/reflect/#SliceOf)
construct new
[`Types`](/pkg/reflect/#Type)
from existing types, for example to construct the type `[]T` given
only `T`.

### time

On FreeBSD, Linux, NetBSD, OS X and OpenBSD, previous versions of the
[`time`](/pkg/time/) package
returned times with microsecond precision.
The Go 1.1 implementation on these
systems now returns times with nanosecond precision.
Programs that write to an external format with microsecond precision
and read it back, expecting to recover the original value, will be affected
by the loss of precision.
There are two new methods of [`Time`](/pkg/time/#Time),
[`Round`](/pkg/time/#Time.Round)
and
[`Truncate`](/pkg/time/#Time.Truncate),
that can be used to remove precision from a time before passing it to
external storage.

The new method
[`YearDay`](/pkg/time/#Time.YearDay)
returns the one-indexed integral day number of the year specified by the time value.

The
[`Timer`](/pkg/time/#Timer)
type has a new method
[`Reset`](/pkg/time/#Timer.Reset)
that modifies the timer to expire after a specified duration.

Finally, the new function
[`ParseInLocation`](/pkg/time/#ParseInLocation)
is like the existing
[`Parse`](/pkg/time/#Parse)
but parses the time in the context of a location (time zone), ignoring
time zone information in the parsed string.
This function addresses a common source of confusion in the time API.

_Updating_:
Code that needs to read and write times using an external format with
lower precision should be modified to use the new methods.

### Exp and old subtrees moved to go.exp and go.text subrepositories

To make it easier for binary distributions to access them if desired, the `exp`
and `old` source subtrees, which are not included in binary distributions,
have been moved to the new `go.exp` subrepository at
`code.google.com/p/go.exp`. To access the `ssa` package,
for example, run

	$ go get code.google.com/p/go.exp/ssa

and then in Go source,

	import "code.google.com/p/go.exp/ssa"

The old package `exp/norm` has also been moved, but to a new repository
`go.text`, where the Unicode APIs and other text-related packages will
be developed.

### New packages

There are three new packages.

  - The [`go/format`](/pkg/go/format/) package provides
    a convenient way for a program to access the formatting capabilities of the
    [`go fmt`](/cmd/go/#hdr-Run_gofmt_on_package_sources) command.
    It has two functions,
    [`Node`](/pkg/go/format/#Node) to format a Go parser
    [`Node`](/pkg/go/ast/#Node),
    and
    [`Source`](/pkg/go/format/#Source)
    to reformat arbitrary Go source code into the standard format as provided by the
    [`go fmt`](/cmd/go/#hdr-Run_gofmt_on_package_sources) command.
  - The [`net/http/cookiejar`](/pkg/net/http/cookiejar/) package provides the basics for managing HTTP cookies.
  - The [`runtime/race`](/pkg/runtime/race/) package provides low-level facilities for data race detection.
    It is internal to the race detector and does not otherwise export any user-visible functionality.

### Minor changes to the library

The following list summarizes a number of minor changes to the library, mostly additions.
See the relevant package documentation for more information about each change.

  - The [`bytes`](/pkg/bytes/) package has two new functions,
    [`TrimPrefix`](/pkg/bytes/#TrimPrefix)
    and
    [`TrimSuffix`](/pkg/bytes/#TrimSuffix),
    with self-evident properties.
    Also, the [`Buffer`](/pkg/bytes/#Buffer) type
    has a new method
    [`Grow`](/pkg/bytes/#Buffer.Grow) that
    provides some control over memory allocation inside the buffer.
    Finally, the
    [`Reader`](/pkg/bytes/#Reader) type now has a
    [`WriteTo`](/pkg/strings/#Reader.WriteTo) method
    so it implements the
    [`io.WriterTo`](/pkg/io/#WriterTo) interface.
  - The [`compress/gzip`](/pkg/compress/gzip/) package has
    a new [`Flush`](/pkg/compress/gzip/#Writer.Flush)
    method for its
    [`Writer`](/pkg/compress/gzip/#Writer)
    type that flushes its underlying `flate.Writer`.
  - The [`crypto/hmac`](/pkg/crypto/hmac/) package has a new function,
    [`Equal`](/pkg/crypto/hmac/#Equal), to compare two MACs.
  - The [`crypto/x509`](/pkg/crypto/x509/) package
    now supports PEM blocks (see
    [`DecryptPEMBlock`](/pkg/crypto/x509/#DecryptPEMBlock) for instance),
    and a new function
    [`ParseECPrivateKey`](/pkg/crypto/x509/#ParseECPrivateKey) to parse elliptic curve private keys.
  - The [`database/sql`](/pkg/database/sql/) package
    has a new
    [`Ping`](/pkg/database/sql/#DB.Ping)
    method for its
    [`DB`](/pkg/database/sql/#DB)
    type that tests the health of the connection.
  - The [`database/sql/driver`](/pkg/database/sql/driver/) package
    has a new
    [`Queryer`](/pkg/database/sql/driver/#Queryer)
    interface that a
    [`Conn`](/pkg/database/sql/driver/#Conn)
    may implement to improve performance.
  - The [`encoding/json`](/pkg/encoding/json/) package's
    [`Decoder`](/pkg/encoding/json/#Decoder)
    has a new method
    [`Buffered`](/pkg/encoding/json/#Decoder.Buffered)
    to provide access to the remaining data in its buffer,
    as well as a new method
    [`UseNumber`](/pkg/encoding/json/#Decoder.UseNumber)
    to unmarshal a value into the new type
    [`Number`](/pkg/encoding/json/#Number),
    a string, rather than a float64.
  - The [`encoding/xml`](/pkg/encoding/xml/) package
    has a new function,
    [`EscapeText`](/pkg/encoding/xml/#EscapeText),
    which writes escaped XML output,
    and a method on
    [`Encoder`](/pkg/encoding/xml/#Encoder),
    [`Indent`](/pkg/encoding/xml/#Encoder.Indent),
    to specify indented output.
  - In the [`go/ast`](/pkg/go/ast/) package, a
    new type [`CommentMap`](/pkg/go/ast/#CommentMap)
    and associated methods makes it easier to extract and process comments in Go programs.
  - In the [`go/doc`](/pkg/go/doc/) package,
    the parser now keeps better track of stylized annotations such as `TODO(joe)`
    throughout the code,
    information that the [`godoc`](/cmd/godoc/)
    command can filter or present according to the value of the `-notes` flag.
  - The undocumented and only partially implemented "noescape" feature of the
    [`html/template`](/pkg/html/template/)
    package has been removed; programs that depend on it will break.
  - The [`image/jpeg`](/pkg/image/jpeg/) package now
    reads progressive JPEG files and handles a few more subsampling configurations.
  - The [`io`](/pkg/io/) package now exports the
    [`io.ByteWriter`](/pkg/io/#ByteWriter) interface to capture the common
    functionality of writing a byte at a time.
    It also exports a new error, [`ErrNoProgress`](/pkg/io/#ErrNoProgress),
    used to indicate a `Read` implementation is looping without delivering data.
  - The [`log/syslog`](/pkg/log/syslog/) package now provides better support
    for OS-specific logging features.
  - The [`math/big`](/pkg/math/big/) package's
    [`Int`](/pkg/math/big/#Int) type
    now has methods
    [`MarshalJSON`](/pkg/math/big/#Int.MarshalJSON)
    and
    [`UnmarshalJSON`](/pkg/math/big/#Int.UnmarshalJSON)
    to convert to and from a JSON representation.
    Also,
    [`Int`](/pkg/math/big/#Int)
    can now convert directly to and from a `uint64` using
    [`Uint64`](/pkg/math/big/#Int.Uint64)
    and
    [`SetUint64`](/pkg/math/big/#Int.SetUint64),
    while
    [`Rat`](/pkg/math/big/#Rat)
    can do the same with `float64` using
    [`Float64`](/pkg/math/big/#Rat.Float64)
    and
    [`SetFloat64`](/pkg/math/big/#Rat.SetFloat64).
  - The [`mime/multipart`](/pkg/mime/multipart/) package
    has a new method for its
    [`Writer`](/pkg/mime/multipart/#Writer),
    [`SetBoundary`](/pkg/mime/multipart/#Writer.SetBoundary),
    to define the boundary separator used to package the output.
    The [`Reader`](/pkg/mime/multipart/#Reader) also now
    transparently decodes any `quoted-printable` parts and removes
    the `Content-Transfer-Encoding` header when doing so.
  - The
    [`net`](/pkg/net/) package's
    [`ListenUnixgram`](/pkg/net/#ListenUnixgram)
    function has changed return types: it now returns a
    [`UnixConn`](/pkg/net/#UnixConn)
    rather than a
    [`UDPConn`](/pkg/net/#UDPConn), which was
    clearly a mistake in Go 1.0.
    Since this API change fixes a bug, it is permitted by the Go 1 compatibility rules.
  - The [`net`](/pkg/net/) package includes a new type,
    [`Dialer`](/pkg/net/#Dialer), to supply options to
    [`Dial`](/pkg/net/#Dialer.Dial).
  - The [`net`](/pkg/net/) package adds support for
    link-local IPv6 addresses with zone qualifiers, such as `fe80::1%lo0`.
    The address structures [`IPAddr`](/pkg/net/#IPAddr),
    [`UDPAddr`](/pkg/net/#UDPAddr), and
    [`TCPAddr`](/pkg/net/#TCPAddr)
    record the zone in a new field, and functions that expect string forms of these addresses, such as
    [`Dial`](/pkg/net/#Dial),
    [`ResolveIPAddr`](/pkg/net/#ResolveIPAddr),
    [`ResolveUDPAddr`](/pkg/net/#ResolveUDPAddr), and
    [`ResolveTCPAddr`](/pkg/net/#ResolveTCPAddr),
    now accept the zone-qualified form.
  - The [`net`](/pkg/net/) package adds
    [`LookupNS`](/pkg/net/#LookupNS) to its suite of resolving functions.
    `LookupNS` returns the [NS records](/pkg/net/#NS) for a host name.
  - The [`net`](/pkg/net/) package adds protocol-specific
    packet reading and writing methods to
    [`IPConn`](/pkg/net/#IPConn)
    ([`ReadMsgIP`](/pkg/net/#IPConn.ReadMsgIP)
    and [`WriteMsgIP`](/pkg/net/#IPConn.WriteMsgIP)) and
    [`UDPConn`](/pkg/net/#UDPConn)
    ([`ReadMsgUDP`](/pkg/net/#UDPConn.ReadMsgUDP) and
    [`WriteMsgUDP`](/pkg/net/#UDPConn.WriteMsgUDP)).
    These are specialized versions of [`PacketConn`](/pkg/net/#PacketConn)'s
    `ReadFrom` and `WriteTo` methods that provide access to out-of-band data associated
    with the packets.
  - The [`net`](/pkg/net/) package adds methods to
    [`UnixConn`](/pkg/net/#UnixConn) to allow closing half of the connection
    ([`CloseRead`](/pkg/net/#UnixConn.CloseRead) and
    [`CloseWrite`](/pkg/net/#UnixConn.CloseWrite)),
    matching the existing methods of [`TCPConn`](/pkg/net/#TCPConn).
  - The [`net/http`](/pkg/net/http/) package includes several new additions.
    [`ParseTime`](/pkg/net/http/#ParseTime) parses a time string, trying
    several common HTTP time formats.
    The [`PostFormValue`](/pkg/net/http/#Request.PostFormValue) method of
    [`Request`](/pkg/net/http/#Request) is like
    [`FormValue`](/pkg/net/http/#Request.FormValue) but ignores URL parameters.
    The [`CloseNotifier`](/pkg/net/http/#CloseNotifier) interface provides a mechanism
    for a server handler to discover when a client has disconnected.
    The `ServeMux` type now has a
    [`Handler`](/pkg/net/http/#ServeMux.Handler) method to access a path's
    `Handler` without executing it.
    The `Transport` can now cancel an in-flight request with
    [`CancelRequest`](/pkg/net/http/#Transport.CancelRequest).
    Finally, the Transport is now more aggressive at closing TCP connections when
    a [`Response.Body`](/pkg/net/http/#Response) is closed before
    being fully consumed.
  - The [`net/mail`](/pkg/net/mail/) package has two new functions,
    [`ParseAddress`](/pkg/net/mail/#ParseAddress) and
    [`ParseAddressList`](/pkg/net/mail/#ParseAddressList),
    to parse RFC 5322-formatted mail addresses into
    [`Address`](/pkg/net/mail/#Address) structures.
  - The [`net/smtp`](/pkg/net/smtp/) package's
    [`Client`](/pkg/net/smtp/#Client) type has a new method,
    [`Hello`](/pkg/net/smtp/#Client.Hello),
    which transmits a `HELO` or `EHLO` message to the server.
  - The [`net/textproto`](/pkg/net/textproto/) package
    has two new functions,
    [`TrimBytes`](/pkg/net/textproto/#TrimBytes) and
    [`TrimString`](/pkg/net/textproto/#TrimString),
    which do ASCII-only trimming of leading and trailing spaces.
  - The new method [`os.FileMode.IsRegular`](/pkg/os/#FileMode.IsRegular) makes it easy to ask if a file is a plain file.
  - The [`os/signal`](/pkg/os/signal/) package has a new function,
    [`Stop`](/pkg/os/signal/#Stop), which stops the package delivering
    any further signals to the channel.
  - The [`regexp`](/pkg/regexp/) package
    now supports Unix-original leftmost-longest matches through the
    [`Regexp.Longest`](/pkg/regexp/#Regexp.Longest)
    method, while
    [`Regexp.Split`](/pkg/regexp/#Regexp.Split) slices
    strings into pieces based on separators defined by the regular expression.
  - The [`runtime/debug`](/pkg/runtime/debug/) package
    has three new functions regarding memory usage.
    The [`FreeOSMemory`](/pkg/runtime/debug/#FreeOSMemory)
    function triggers a run of the garbage collector and then attempts to return unused
    memory to the operating system;
    the [`ReadGCStats`](/pkg/runtime/debug/#ReadGCStats)
    function retrieves statistics about the collector; and
    [`SetGCPercent`](/pkg/runtime/debug/#SetGCPercent)
    provides a programmatic way to control how often the collector runs,
    including disabling it altogether.
  - The [`sort`](/pkg/sort/) package has a new function,
    [`Reverse`](/pkg/sort/#Reverse).
    Wrapping the argument of a call to
    [`sort.Sort`](/pkg/sort/#Sort)
    with a call to `Reverse` causes the sort order to be reversed.
  - The [`strings`](/pkg/strings/) package has two new functions,
    [`TrimPrefix`](/pkg/strings/#TrimPrefix)
    and
    [`TrimSuffix`](/pkg/strings/#TrimSuffix)
    with self-evident properties, and the new method
    [`Reader.WriteTo`](/pkg/strings/#Reader.WriteTo) so the
    [`Reader`](/pkg/strings/#Reader)
    type now implements the
    [`io.WriterTo`](/pkg/io/#WriterTo) interface.
  - The [`syscall`](/pkg/syscall/) package's
    [`Fchflags`](/pkg/syscall/#Fchflags) function on various BSDs
    (including Darwin) has changed signature.
    It now takes an int as the first parameter instead of a string.
    Since this API change fixes a bug, it is permitted by the Go 1 compatibility rules.
  - The [`syscall`](/pkg/syscall/) package also has received many updates
    to make it more inclusive of constants and system calls for each supported operating system.
  - The [`testing`](/pkg/testing/) package now automates the generation of allocation
    statistics in tests and benchmarks using the new
    [`AllocsPerRun`](/pkg/testing/#AllocsPerRun) function. And the
    [`ReportAllocs`](/pkg/testing/#B.ReportAllocs)
    method on [`testing.B`](/pkg/testing/#B) will enable printing of
    memory allocation statistics for the calling benchmark. It also introduces the
    [`AllocsPerOp`](/pkg/testing/#BenchmarkResult.AllocsPerOp) method of
    [`BenchmarkResult`](/pkg/testing/#BenchmarkResult).
    There is also a new
    [`Verbose`](/pkg/testing/#Verbose) function to test the state of the `-v`
    command-line flag,
    and a new
    [`Skip`](/pkg/testing/#B.Skip) method of
    [`testing.B`](/pkg/testing/#B) and
    [`testing.T`](/pkg/testing/#T)
    to simplify skipping an inappropriate test.
  - In the [`text/template`](/pkg/text/template/)
    and
    [`html/template`](/pkg/html/template/) packages,
    templates can now use parentheses to group the elements of pipelines, simplifying the construction of complex pipelines.
    Also, as part of the new parser, the
    [`Node`](/pkg/text/template/parse/#Node) interface got two new methods to provide
    better error reporting.
    Although this violates the Go 1 compatibility rules,
    no existing code should be affected because this interface is explicitly intended only to be used
    by the
    [`text/template`](/pkg/text/template/)
    and
    [`html/template`](/pkg/html/template/)
    packages and there are safeguards to guarantee that.
  - The implementation of the [`unicode`](/pkg/unicode/) package has been updated to Unicode version 6.2.0.
  - In the [`unicode/utf8`](/pkg/unicode/utf8/) package,
    the new function [`ValidRune`](/pkg/unicode/utf8/#ValidRune) reports whether the rune is a valid Unicode code point.
    To be valid, a rune must be in range and not be a surrogate half.

---
Source: The Go project, https://go.dev/doc/go1.1. Licence: BSD 3-Clause, text CC BY 4.0.
