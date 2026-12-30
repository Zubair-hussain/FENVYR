# Introduction to Go 1.2: Changes to the standard library

### The archive/tar and archive/zip packages

The
[`archive/tar`](/pkg/archive/tar/)
and
[`archive/zip`](/pkg/archive/zip/)
packages have had a change to their semantics that may break existing programs.
The issue is that they both provided an implementation of the
[`os.FileInfo`](/pkg/os/#FileInfo)
interface that was not compliant with the specification for that interface.
In particular, their `Name` method returned the full
path name of the entry, but the interface specification requires that
the method return only the base name (final path element).

_Updating_: Since this behavior was newly implemented and
a bit obscure, it is possible that no code depends on the broken behavior.
If there are programs that do depend on it, they will need to be identified
and fixed manually.

### The new encoding package

There is a new package, [`encoding`](/pkg/encoding/),
that defines a set of standard encoding interfaces that may be used to
build custom marshalers and unmarshalers for packages such as
[`encoding/xml`](/pkg/encoding/xml/),
[`encoding/json`](/pkg/encoding/json/),
and
[`encoding/binary`](/pkg/encoding/binary/).
These new interfaces have been used to tidy up some implementations in
the standard library.

The new interfaces are called
[`BinaryMarshaler`](/pkg/encoding/#BinaryMarshaler),
[`BinaryUnmarshaler`](/pkg/encoding/#BinaryUnmarshaler),
[`TextMarshaler`](/pkg/encoding/#TextMarshaler),
and
[`TextUnmarshaler`](/pkg/encoding/#TextUnmarshaler).
Full details are in the [documentation](/pkg/encoding/) for the package
and a separate [design document](/s/go12encoding).

### The fmt package

The [`fmt`](/pkg/fmt/) package's formatted print
routines such as [`Printf`](/pkg/fmt/#Printf)
now allow the data items to be printed to be accessed in arbitrary order
by using an indexing operation in the formatting specifications.
Wherever an argument is to be fetched from the argument list for formatting,
either as the value to be formatted or as a width or specification integer,
a new optional indexing notation `[`_n_`]`
fetches argument _n_ instead.
The value of _n_ is 1-indexed.
After such an indexing operating, the next argument to be fetched by normal
processing will be _n_+1.

For example, the normal `Printf` call

	fmt.Sprintf("%c %c %c\n", 'a', 'b', 'c')

would create the string `"a b c"`, but with indexing operations like this,

	fmt.Sprintf("%[3]c %[1]c %c\n", 'a', 'b', 'c')

the result is "`"c a b"`. The `[3]` index accesses the third formatting
argument, which is `'c'`, `[1]` accesses the first, `'a'`,
and then the next fetch accesses the argument following that one, `'b'`.

The motivation for this feature is programmable format statements to access
the arguments in different order for localization, but it has other uses:

	log.Printf("trace: value %v of type %[1]T\n", expensiveFunction(a.b[c]))

_Updating_: The change to the syntax of format specifications
is strictly backwards compatible, so it affects no working programs.

### The text/template and html/template packages

The
[`text/template`](/pkg/text/template/) package
has a couple of changes in Go 1.2, both of which are also mirrored in the
[`html/template`](/pkg/html/template/) package.

First, there are new default functions for comparing basic types.
The functions are listed in this table, which shows their names and
the associated familiar comparison operator.

Name Operator

`eq` `==`

`ne` `!=`

`lt` `<`

`le` `<=`

`gt` `>`

`ge` `>=`

These functions behave slightly differently from the corresponding Go operators.
First, they operate only on basic types (`bool`, `int`,
`float64`, `string`, etc.).
(Go allows comparison of arrays and structs as well, under some circumstances.)
Second, values can be compared as long as they are the same sort of value:
any signed integer value can be compared to any other signed integer value for example. (Go
does not permit comparing an `int8` and an `int16`).
Finally, the `eq` function (only) allows comparison of the first
argument with one or more following arguments. The template in this example,

	{{if eq .A 1 2 3}} equal {{else}} not equal {{end}}

reports "equal" if `.A` is equal to _any_ of 1, 2, or 3.

The second change is that a small addition to the grammar makes "if else if" chains easier to write.
Instead of writing,

	{{if eq .A 1}} X {{else}} {{if eq .A 2}} Y {{end}} {{end}}

one can fold the second "if" into the "else" and have only one "end", like this:

	{{if eq .A 1}} X {{else if eq .A 2}} Y {{end}}

The two forms are identical in effect; the difference is just in the syntax.

_Updating_: Neither the "else if" change nor the comparison functions
affect existing programs. Those that
already define functions called `eq` and so on through a function
map are unaffected because the associated function map will override the new
default function definitions.

### New packages

There are two new packages.

  - The [`encoding`](/pkg/encoding/) package is
    [described above](#encoding).
  - The [`image/color/palette`](/pkg/image/color/palette/) package
    provides standard color palettes.

### Minor changes to the library

The following list summarizes a number of minor changes to the library, mostly additions.
See the relevant package documentation for more information about each change.

  - The [`archive/zip`](/pkg/archive/zip/) package
    adds the
    [`DataOffset`](/pkg/archive/zip/#File.DataOffset) accessor
    to return the offset of a file's (possibly compressed) data within the archive.
  - The [`bufio`](/pkg/bufio/) package
    adds [`Reset`](/pkg/bufio/#Reader.Reset)
    methods to [`Reader`](/pkg/bufio/#Reader) and
    [`Writer`](/pkg/bufio/#Writer).
    These methods allow the [`Readers`](/pkg/io/#Reader)
    and [`Writers`](/pkg/io/#Writer)
    to be re-used on new input and output readers and writers, saving
    allocation overhead.
  - The [`compress/bzip2`](/pkg/compress/bzip2/)
    can now decompress concatenated archives.
  - The [`compress/flate`](/pkg/compress/flate/)
    package adds a [`Reset`](/pkg/compress/flate/#Writer.Reset)
    method on the [`Writer`](/pkg/compress/flate/#Writer),
    to make it possible to reduce allocation when, for instance, constructing an
    archive to hold multiple compressed files.
  - The [`compress/gzip`](/pkg/compress/gzip/) package's
    [`Writer`](/pkg/compress/gzip/#Writer) type adds a
    [`Reset`](/pkg/compress/gzip/#Writer.Reset)
    so it may be reused.
  - The [`compress/zlib`](/pkg/compress/zlib/) package's
    [`Writer`](/pkg/compress/zlib/#Writer) type adds a
    [`Reset`](/pkg/compress/zlib/#Writer.Reset)
    so it may be reused.
  - The [`container/heap`](/pkg/container/heap/) package
    adds a [`Fix`](/pkg/container/heap/#Fix)
    method to provide a more efficient way to update an item's position in the heap.
  - The [`container/list`](/pkg/container/list/) package
    adds the [`MoveBefore`](/pkg/container/list/#List.MoveBefore)
    and
    [`MoveAfter`](/pkg/container/list/#List.MoveAfter)
    methods, which implement the obvious rearrangement.
  - The [`crypto/cipher`](/pkg/crypto/cipher/) package
    adds the new GCM mode (Galois Counter Mode), which is almost always
    used with AES encryption.
  - The
    [`crypto/md5`](/pkg/crypto/md5/) package
    adds a new [`Sum`](/pkg/crypto/md5/#Sum) function
    to simplify hashing without sacrificing performance.
  - Similarly, the
    [`crypto/sha1`](/pkg/crypto/md5/) package
    adds a new [`Sum`](/pkg/crypto/sha1/#Sum) function.
  - Also, the
    [`crypto/sha256`](/pkg/crypto/sha256/) package
    adds [`Sum256`](/pkg/crypto/sha256/#Sum256)
    and [`Sum224`](/pkg/crypto/sha256/#Sum224) functions.
  - Finally, the [`crypto/sha512`](/pkg/crypto/sha512/) package
    adds [`Sum512`](/pkg/crypto/sha512/#Sum512) and
    [`Sum384`](/pkg/crypto/sha512/#Sum384) functions.
  - The [`crypto/x509`](/pkg/crypto/x509/) package
    adds support for reading and writing arbitrary extensions.
  - The [`crypto/tls`](/pkg/crypto/tls/) package adds
    support for TLS 1.1, 1.2 and AES-GCM.
  - The [`database/sql`](/pkg/database/sql/) package adds a
    [`SetMaxOpenConns`](/pkg/database/sql/#DB.SetMaxOpenConns)
    method on [`DB`](/pkg/database/sql/#DB) to limit the
    number of open connections to the database.
  - The [`encoding/csv`](/pkg/encoding/csv/) package
    now always allows trailing commas on fields.
  - The [`encoding/gob`](/pkg/encoding/gob/) package
    now treats channel and function fields of structures as if they were unexported,
    even if they are not. That is, it ignores them completely. Previously they would
    trigger an error, which could cause unexpected compatibility problems if an
    embedded structure added such a field.
    The package also now supports the generic `BinaryMarshaler` and
    `BinaryUnmarshaler` interfaces of the
    [`encoding`](/pkg/encoding/) package
    described above.
  - The [`encoding/json`](/pkg/encoding/json/) package
    now will always escape ampersands as "\u0026" when printing strings.
    It will now accept but correct invalid UTF-8 in
    [`Marshal`](/pkg/encoding/json/#Marshal)
    (such input was previously rejected).
    Finally, it now supports the generic encoding interfaces of the
    [`encoding`](/pkg/encoding/) package
    described above.
  - The [`encoding/xml`](/pkg/encoding/xml/) package
    now allows attributes stored in pointers to be marshaled.
    It also supports the generic encoding interfaces of the
    [`encoding`](/pkg/encoding/) package
    described above through the new
    [`Marshaler`](/pkg/encoding/xml/#Marshaler),
    [`Unmarshaler`](/pkg/encoding/xml/#Unmarshaler),
    and related
    [`MarshalerAttr`](/pkg/encoding/xml/#MarshalerAttr) and
    [`UnmarshalerAttr`](/pkg/encoding/xml/#UnmarshalerAttr)
    interfaces.
    The package also adds a
    [`Flush`](/pkg/encoding/xml/#Encoder.Flush) method
    to the
    [`Encoder`](/pkg/encoding/xml/#Encoder)
    type for use by custom encoders. See the documentation for
    [`EncodeToken`](/pkg/encoding/xml/#Encoder.EncodeToken)
    to see how to use it.
  - The [`flag`](/pkg/flag/) package now
    has a [`Getter`](/pkg/flag/#Getter) interface
    to allow the value of a flag to be retrieved. Due to the
    Go 1 compatibility guidelines, this method cannot be added to the existing
    [`Value`](/pkg/flag/#Value)
    interface, but all the existing standard flag types implement it.
    The package also now exports the [`CommandLine`](/pkg/flag/#CommandLine)
    flag set, which holds the flags from the command line.
  - The [`go/ast`](/pkg/go/ast/) package's
    [`SliceExpr`](/pkg/go/ast/#SliceExpr) struct
    has a new boolean field, `Slice3`, which is set to true
    when representing a slice expression with three indices (two colons).
    The default is false, representing the usual two-index form.
  - The [`go/build`](/pkg/go/build/) package adds
    the `AllTags` field
    to the [`Package`](/pkg/go/build/#Package) type,
    to make it easier to process build tags.
  - The [`image/draw`](/pkg/image/draw/) package now
    exports an interface, [`Drawer`](/pkg/image/draw/#Drawer),
    that wraps the standard [`Draw`](/pkg/image/draw/#Draw) method.
    The Porter-Duff operators now implement this interface, in effect binding an operation to
    the draw operator rather than providing it explicitly.
    Given a paletted image as its destination, the new
    [`FloydSteinberg`](/pkg/image/draw/#FloydSteinberg)
    implementation of the
    [`Drawer`](/pkg/image/draw/#Drawer)
    interface will use the Floyd-Steinberg error diffusion algorithm to draw the image.
    To create palettes suitable for such processing, the new
    [`Quantizer`](/pkg/image/draw/#Quantizer) interface
    represents implementations of quantization algorithms that choose a palette
    given a full-color image.
    There are no implementations of this interface in the library.
  - The [`image/gif`](/pkg/image/gif/) package
    can now create GIF files using the new
    [`Encode`](/pkg/image/gif/#Encode)
    and [`EncodeAll`](/pkg/image/gif/#EncodeAll)
    functions.
    Their options argument allows specification of an image
    [`Quantizer`](/pkg/image/draw/#Quantizer) to use;
    if it is `nil`, the generated GIF will use the
    [`Plan9`](/pkg/image/color/palette/#Plan9)
    color map (palette) defined in the new
    [`image/color/palette`](/pkg/image/color/palette/) package.
    The options also specify a
    [`Drawer`](/pkg/image/draw/#Drawer)
    to use to create the output image;
    if it is `nil`, Floyd-Steinberg error diffusion is used.
  - The [`Copy`](/pkg/io/#Copy) method of the
    [`io`](/pkg/io/) package now prioritizes its
    arguments differently.
    If one argument implements [`WriterTo`](/pkg/io/#WriterTo)
    and the other implements [`ReaderFrom`](/pkg/io/#ReaderFrom),
    [`Copy`](/pkg/io/#Copy) will now invoke
    [`WriterTo`](/pkg/io/#WriterTo) to do the work,
    so that less intermediate buffering is required in general.
  - The [`net`](/pkg/net/) package requires cgo by default
    because the host operating system must in general mediate network call setup.
    On some systems, though, it is possible to use the network without cgo, and useful
    to do so, for instance to avoid dynamic linking.
    The new build tag `netgo` (off by default) allows the construction of a
    `net` package in pure Go on those systems where it is possible.
  - The [`net`](/pkg/net/) package adds a new field
    `DualStack` to the [`Dialer`](/pkg/net/#Dialer)
    struct for TCP connection setup using a dual IP stack as described in
    [RFC 6555](https://tools.ietf.org/html/rfc6555).
  - The [`net/http`](/pkg/net/http/) package will no longer
    transmit cookies that are incorrect according to
    [RFC 6265](https://tools.ietf.org/html/rfc6265).
    It just logs an error and sends nothing.
    Also,
    the [`net/http`](/pkg/net/http/) package's
    [`ReadResponse`](/pkg/net/http/#ReadResponse)
    function now permits the `*Request` parameter to be `nil`,
    whereupon it assumes a GET request.
    Finally, an HTTP server will now serve HEAD
    requests transparently, without the need for special casing in handler code.
    While serving a HEAD request, writes to a
    [`Handler`](/pkg/net/http/#Handler)'s
    [`ResponseWriter`](/pkg/net/http/#ResponseWriter)
    are absorbed by the
    [`Server`](/pkg/net/http/#Server)
    and the client receives an empty body as required by the HTTP specification.
  - The [`os/exec`](/pkg/os/exec/) package's
    [`Cmd.StdinPipe`](/pkg/os/exec/#Cmd.StdinPipe) method
    returns an `io.WriteCloser`, but has changed its concrete
    implementation from `*os.File` to an unexported type that embeds
    `*os.File`, and it is now safe to close the returned value.
    Before Go 1.2, there was an unavoidable race that this change fixes.
    Code that needs access to the methods of `*os.File` can use an
    interface type assertion, such as `wc.(interface{ Sync() error })`.
  - The [`runtime`](/pkg/runtime/) package relaxes
    the constraints on finalizer functions in
    [`SetFinalizer`](/pkg/runtime/#SetFinalizer): the
    actual argument can now be any type that is assignable to the formal type of
    the function, as is the case for any normal function call in Go.
  - The [`sort`](/pkg/sort/) package has a new
    [`Stable`](/pkg/sort/#Stable) function that implements
    stable sorting. It is less efficient than the normal sort algorithm, however.
  - The [`strings`](/pkg/strings/) package adds
    an [`IndexByte`](/pkg/strings/#IndexByte)
    function for consistency with the [`bytes`](/pkg/bytes/) package.
  - The [`sync/atomic`](/pkg/sync/atomic/) package
    adds a new set of swap functions that atomically exchange the argument with the
    value stored in the pointer, returning the old value.
    The functions are
    [`SwapInt32`](/pkg/sync/atomic/#SwapInt32),
    [`SwapInt64`](/pkg/sync/atomic/#SwapInt64),
    [`SwapUint32`](/pkg/sync/atomic/#SwapUint32),
    [`SwapUint64`](/pkg/sync/atomic/#SwapUint64),
    [`SwapUintptr`](/pkg/sync/atomic/#SwapUintptr),
    and
    [`SwapPointer`](/pkg/sync/atomic/#SwapPointer),
    which swaps an `unsafe.Pointer`.
  - The [`syscall`](/pkg/syscall/) package now implements
    [`Sendfile`](/pkg/syscall/#Sendfile) for Darwin.
  - The [`testing`](/pkg/testing/) package
    now exports the [`TB`](/pkg/testing/#TB) interface.
    It records the methods in common with the
    [`T`](/pkg/testing/#T)
    and
    [`B`](/pkg/testing/#B) types,
    to make it easier to share code between tests and benchmarks.
    Also, the
    [`AllocsPerRun`](/pkg/testing/#AllocsPerRun)
    function now quantizes the return value to an integer (although it
    still has type `float64`), to round off any error caused by
    initialization and make the result more repeatable.
  - The [`text/template`](/pkg/text/template/) package
    now automatically dereferences pointer values when evaluating the arguments
    to "escape" functions such as "html", to bring the behavior of such functions
    in agreement with that of other printing functions such as "printf".
  - In the [`time`](/pkg/time/) package, the
    [`Parse`](/pkg/time/#Parse) function
    and
    [`Format`](/pkg/time/#Time.Format)
    method
    now handle time zone offsets with seconds, such as in the historical
    date "1871-01-01T05:33:02+00:34:08".
    Also, pattern matching in the formats for those routines is stricter: a non-lowercase letter
    must now follow the standard words such as "Jan" and "Mon".
  - The [`unicode`](/pkg/unicode/) package
    adds [`In`](/pkg/unicode/#In),
    a nicer-to-use but equivalent version of the original
    [`IsOneOf`](/pkg/unicode/#IsOneOf),
    to see whether a character is a member of a Unicode category.

---
Source: The Go project, https://go.dev/doc/go1.2. Licence: BSD 3-Clause, text CC BY 4.0.
