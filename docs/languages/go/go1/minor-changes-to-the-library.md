# Introduction to Go 1: Minor changes to the library

This section describes smaller changes, such as those to less commonly
used packages or that affect
few programs beyond the need to run `go` `fix`.
This category includes packages that are new in Go 1.
Collectively they improve portability, regularize behavior, and
make the interfaces more modern and Go-like.

### The archive/zip package

In Go 1, [`*zip.Writer`](/pkg/archive/zip/#Writer) no
longer has a `Write` method. Its presence was a mistake.

_Updating_:
What little code is affected will be caught by the compiler and must be updated by hand.

### The bufio package

In Go 1, [`bufio.NewReaderSize`](/pkg/bufio/#NewReaderSize)
and
[`bufio.NewWriterSize`](/pkg/bufio/#NewWriterSize)
functions no longer return an error for invalid sizes.
If the argument size is too small or invalid, it is adjusted.

_Updating_:
Running `go` `fix` will update calls that assign the error to \_.
Calls that aren't fixed will be caught by the compiler and must be updated by hand.

### The compress/flate, compress/gzip and compress/zlib packages

In Go 1, the `NewWriterXxx` functions in
[`compress/flate`](/pkg/compress/flate),
[`compress/gzip`](/pkg/compress/gzip) and
[`compress/zlib`](/pkg/compress/zlib)
all return `(*Writer, error)` if they take a compression level,
and `*Writer` otherwise. Package `gzip`'s
`Compressor` and `Decompressor` types have been renamed
to `Writer` and `Reader`. Package `flate`'s
`WrongValueError` type has been removed.

_Updating_
Running `go` `fix` will update old names and calls that assign the error to \_.
Calls that aren't fixed will be caught by the compiler and must be updated by hand.

### The crypto/aes and crypto/des packages

In Go 1, the `Reset` method has been removed. Go does not guarantee
that memory is not copied and therefore this method was misleading.

The cipher-specific types `*aes.Cipher`, `*des.Cipher`,
and `*des.TripleDESCipher` have been removed in favor of
`cipher.Block`.

_Updating_:
Remove the calls to Reset. Replace uses of the specific cipher types with
cipher.Block.

### The crypto/elliptic package

In Go 1, [`elliptic.Curve`](/pkg/crypto/elliptic/#Curve)
has been made an interface to permit alternative implementations. The curve
parameters have been moved to the
[`elliptic.CurveParams`](/pkg/crypto/elliptic/#CurveParams)
structure.

_Updating_:
Existing users of `*elliptic.Curve` will need to change to
simply `elliptic.Curve`. Calls to `Marshal`,
`Unmarshal` and `GenerateKey` are now functions
in `crypto/elliptic` that take an `elliptic.Curve`
as their first argument.

### The crypto/hmac package

In Go 1, the hash-specific functions, such as `hmac.NewMD5`, have
been removed from `crypto/hmac`. Instead, `hmac.New` takes
a function that returns a `hash.Hash`, such as `md5.New`.

_Updating_:
Running `go` `fix` will perform the needed changes.

### The crypto/x509 package

In Go 1, the
[`CreateCertificate`](/pkg/crypto/x509/#CreateCertificate)
function and
[`CreateCRL`](/pkg/crypto/x509/#Certificate.CreateCRL)
method in `crypto/x509` have been altered to take an
`interface{}` where they previously took a `*rsa.PublicKey`
or `*rsa.PrivateKey`. This will allow other public key algorithms
to be implemented in the future.

_Updating_:
No changes will be needed.

### The encoding/binary package

In Go 1, the `binary.TotalSize` function has been replaced by
[`Size`](/pkg/encoding/binary/#Size),
which takes an `interface{}` argument rather than
a `reflect.Value`.

_Updating_:
What little code is affected will be caught by the compiler and must be updated by hand.

### The encoding/xml package

In Go 1, the [`xml`](/pkg/encoding/xml/) package
has been brought closer in design to the other marshaling packages such
as [`encoding/gob`](/pkg/encoding/gob/).

The old `Parser` type is renamed
[`Decoder`](/pkg/encoding/xml/#Decoder) and has a new
[`Decode`](/pkg/encoding/xml/#Decoder.Decode) method. An
[`Encoder`](/pkg/encoding/xml/#Encoder) type was also introduced.

The functions [`Marshal`](/pkg/encoding/xml/#Marshal)
and [`Unmarshal`](/pkg/encoding/xml/#Unmarshal)
work with `[]byte` values now. To work with streams,
use the new [`Encoder`](/pkg/encoding/xml/#Encoder)
and [`Decoder`](/pkg/encoding/xml/#Decoder) types.

When marshaling or unmarshaling values, the format of supported flags in
field tags has changed to be closer to the
[`json`](/pkg/encoding/json) package
(`` `xml:"name,flag"` ``). The matching done between field tags, field
names, and the XML attribute and element names is now case-sensitive.
The `XMLName` field tag, if present, must also match the name
of the XML element being marshaled.

_Updating_:
Running `go` `fix` will update most uses of the package except for some calls to
`Unmarshal`. Special care must be taken with field tags,
since the fix tool will not update them and if not fixed by hand they will
misbehave silently in some cases. For example, the old
`"attr"` is now written `",attr"` while plain
`"attr"` remains valid but with a different meaning.

### The expvar package

In Go 1, the `RemoveAll` function has been removed.
The `Iter` function and Iter method on `*Map` have
been replaced by
[`Do`](/pkg/expvar/#Do)
and
[`(*Map).Do`](/pkg/expvar/#Map.Do).

_Updating_:
Most code using `expvar` will not need changing. The rare code that used
`Iter` can be updated to pass a closure to `Do` to achieve the same effect.

### The flag package

In Go 1, the interface [`flag.Value`](/pkg/flag/#Value) has changed slightly.
The `Set` method now returns an `error` instead of
a `bool` to indicate success or failure.

There is also a new kind of flag, `Duration`, to support argument
values specifying time intervals.
Values for such flags must be given units, just as `time.Duration`
formats them: `10s`, `1h30m`, etc.

{{code "/doc/progs/go1.go" `/timeout/`}}

_Updating_:
Programs that implement their own flags will need minor manual fixes to update their
`Set` methods.
The `Duration` flag is new and affects no existing code.

### The go/\* packages

Several packages under `go` have slightly revised APIs.

A concrete `Mode` type was introduced for configuration mode flags
in the packages
[`go/scanner`](/pkg/go/scanner/),
[`go/parser`](/pkg/go/parser/),
[`go/printer`](/pkg/go/printer/), and
[`go/doc`](/pkg/go/doc/).

The modes `AllowIllegalChars` and `InsertSemis` have been removed
from the [`go/scanner`](/pkg/go/scanner/) package. They were mostly
useful for scanning text other then Go source files. Instead, the
[`text/scanner`](/pkg/text/scanner/) package should be used
for that purpose.

The [`ErrorHandler`](/pkg/go/scanner/#ErrorHandler) provided
to the scanner's [`Init`](/pkg/go/scanner/#Scanner.Init) method is
now simply a function rather than an interface. The `ErrorVector` type has
been removed in favor of the (existing) [`ErrorList`](/pkg/go/scanner/#ErrorList)
type, and the `ErrorVector` methods have been migrated. Instead of embedding
an `ErrorVector` in a client of the scanner, now a client should maintain
an `ErrorList`.

The set of parse functions provided by the [`go/parser`](/pkg/go/parser/)
package has been reduced to the primary parse function
[`ParseFile`](/pkg/go/parser/#ParseFile), and a couple of
convenience functions [`ParseDir`](/pkg/go/parser/#ParseDir)
and [`ParseExpr`](/pkg/go/parser/#ParseExpr).

The [`go/printer`](/pkg/go/printer/) package supports an additional
configuration mode [`SourcePos`](/pkg/go/printer/#Mode);
if set, the printer will emit `//line` comments such that the generated
output contains the original source code position information. The new type
[`CommentedNode`](/pkg/go/printer/#CommentedNode) can be
used to provide comments associated with an arbitrary
[`ast.Node`](/pkg/go/ast/#Node) (until now only
[`ast.File`](/pkg/go/ast/#File) carried comment information).

The type names of the [`go/doc`](/pkg/go/doc/) package have been
streamlined by removing the `Doc` suffix: `PackageDoc`
is now `Package`, `ValueDoc` is `Value`, etc.
Also, all types now consistently have a `Name` field (or `Names`,
in the case of type `Value`) and `Type.Factories` has become
`Type.Funcs`.
Instead of calling `doc.NewPackageDoc(pkg, importpath)`,
documentation for a package is created with:

	    doc.New(pkg, importpath, mode)

where the new `mode` parameter specifies the operation mode:
if set to [`AllDecls`](/pkg/go/doc/#AllDecls), all declarations
(not just exported ones) are considered.
The function `NewFileDoc` was removed, and the function
`CommentText` has become the method
[`Text`](/pkg/go/ast/#CommentGroup.Text) of
[`ast.CommentGroup`](/pkg/go/ast/#CommentGroup).

In package [`go/token`](/pkg/go/token/), the
[`token.FileSet`](/pkg/go/token/#FileSet) method `Files`
(which originally returned a channel of `*token.File`s) has been replaced
with the iterator [`Iterate`](/pkg/go/token/#FileSet.Iterate) that
accepts a function argument instead.

In package [`go/build`](/pkg/go/build/), the API
has been nearly completely replaced.
The package still computes Go package information
but it does not run the build: the `Cmd` and `Script`
types are gone.
(To build code, use the new
[`go`](/cmd/go/) command instead.)
The `DirInfo` type is now named
[`Package`](/pkg/go/build/#Package).
`FindTree` and `ScanDir` are replaced by
[`Import`](/pkg/go/build/#Import)
and
[`ImportDir`](/pkg/go/build/#ImportDir).

_Updating_:
Code that uses packages in `go` will have to be updated by hand; the
compiler will reject incorrect uses. Templates used in conjunction with any of the
`go/doc` types may need manual fixes; the renamed fields will lead
to run-time errors.

### The hash package

In Go 1, the definition of [`hash.Hash`](/pkg/hash/#Hash) includes
a new method, `BlockSize`. This new method is used primarily in the
cryptographic libraries.

The `Sum` method of the
[`hash.Hash`](/pkg/hash/#Hash) interface now takes a
`[]byte` argument, to which the hash value will be appended.
The previous behavior can be recreated by adding a `nil` argument to the call.

_Updating_:
Existing implementations of `hash.Hash` will need to add a
`BlockSize` method. Hashes that process the input one byte at
a time can implement `BlockSize` to return 1.
Running `go` `fix` will update calls to the `Sum` methods of the various
implementations of `hash.Hash`.

_Updating_:
Since the package's functionality is new, no updating is necessary.

### The http package

In Go 1 the [`http`](/pkg/net/http/) package is refactored,
putting some of the utilities into a
[`httputil`](/pkg/net/http/httputil/) subdirectory.
These pieces are only rarely needed by HTTP clients.
The affected items are:

  - ClientConn
  - DumpRequest
  - DumpRequestOut
  - DumpResponse
  - NewChunkedReader
  - NewChunkedWriter
  - NewClientConn
  - NewProxyClientConn
  - NewServerConn
  - NewSingleHostReverseProxy
  - ReverseProxy
  - ServerConn

The `Request.RawURL` field has been removed; it was a
historical artifact.

The `Handle` and `HandleFunc`
functions, and the similarly-named methods of `ServeMux`,
now panic if an attempt is made to register the same pattern twice.

_Updating_:
Running `go` `fix` will update the few programs that are affected except for
uses of `RawURL`, which must be fixed by hand.

### The image package

The [`image`](/pkg/image/) package has had a number of
minor changes, rearrangements and renamings.

Most of the color handling code has been moved into its own package,
[`image/color`](/pkg/image/color/).
For the elements that moved, a symmetry arises; for instance,
each pixel of an
[`image.RGBA`](/pkg/image/#RGBA)
is a
[`color.RGBA`](/pkg/image/color/#RGBA).

The old `image/ycbcr` package has been folded, with some
renamings, into the
[`image`](/pkg/image/)
and
[`image/color`](/pkg/image/color/)
packages.

The old `image.ColorImage` type is still in the `image`
package but has been renamed
[`image.Uniform`](/pkg/image/#Uniform),
while `image.Tiled` has been removed.

This table lists the renamings.

Old
New

image.Color color.Color

image.ColorModel color.Model

image.ColorModelFunc color.ModelFunc

image.PalettedColorModel color.Palette

image.RGBAColor color.RGBA

image.RGBA64Color color.RGBA64

image.NRGBAColor color.NRGBA

image.NRGBA64Color color.NRGBA64

image.AlphaColor color.Alpha

image.Alpha16Color color.Alpha16

image.GrayColor color.Gray

image.Gray16Color color.Gray16

image.RGBAColorModel color.RGBAModel

image.RGBA64ColorModel color.RGBA64Model

image.NRGBAColorModel color.NRGBAModel

image.NRGBA64ColorModel color.NRGBA64Model

image.AlphaColorModel color.AlphaModel

image.Alpha16ColorModel color.Alpha16Model

image.GrayColorModel color.GrayModel

image.Gray16ColorModel color.Gray16Model

ycbcr.RGBToYCbCr color.RGBToYCbCr

ycbcr.YCbCrToRGB color.YCbCrToRGB

ycbcr.YCbCrColorModel color.YCbCrModel

ycbcr.YCbCrColor color.YCbCr

ycbcr.YCbCr image.YCbCr

ycbcr.SubsampleRatio444 image.YCbCrSubsampleRatio444

ycbcr.SubsampleRatio422 image.YCbCrSubsampleRatio422

ycbcr.SubsampleRatio420 image.YCbCrSubsampleRatio420

image.ColorImage image.Uniform

The image package's `New` functions
([`NewRGBA`](/pkg/image/#NewRGBA),
[`NewRGBA64`](/pkg/image/#NewRGBA64), etc.)
take an [`image.Rectangle`](/pkg/image/#Rectangle) as an argument
instead of four integers.

Finally, there are new predefined `color.Color` variables
[`color.Black`](/pkg/image/color/#Black),
[`color.White`](/pkg/image/color/#White),
[`color.Opaque`](/pkg/image/color/#Opaque)
and
[`color.Transparent`](/pkg/image/color/#Transparent).

_Updating_:
Running `go` `fix` will update almost all code affected by the change.

### The log/syslog package

In Go 1, the [`syslog.NewLogger`](/pkg/log/syslog/#NewLogger)
function returns an error as well as a `log.Logger`.

_Updating_:
What little code is affected will be caught by the compiler and must be updated by hand.

### The mime package

In Go 1, the [`FormatMediaType`](/pkg/mime/#FormatMediaType) function
of the `mime` package has been simplified to make it
consistent with
[`ParseMediaType`](/pkg/mime/#ParseMediaType).
It now takes `"text/html"` rather than `"text"` and `"html"`.

_Updating_:
What little code is affected will be caught by the compiler and must be updated by hand.

### The net package

In Go 1, the various `SetTimeout`,
`SetReadTimeout`, and `SetWriteTimeout` methods
have been replaced with
[`SetDeadline`](/pkg/net/#IPConn.SetDeadline),
[`SetReadDeadline`](/pkg/net/#IPConn.SetReadDeadline), and
[`SetWriteDeadline`](/pkg/net/#IPConn.SetWriteDeadline),
respectively. Rather than taking a timeout value in nanoseconds that
apply to any activity on the connection, the new methods set an
absolute deadline (as a `time.Time` value) after which
reads and writes will time out and no longer block.

There are also new functions
[`net.DialTimeout`](/pkg/net/#DialTimeout)
to simplify timing out dialing a network address and
[`net.ListenMulticastUDP`](/pkg/net/#ListenMulticastUDP)
to allow multicast UDP to listen concurrently across multiple listeners.
The `net.ListenMulticastUDP` function replaces the old
`JoinGroup` and `LeaveGroup` methods.

_Updating_:
Code that uses the old methods will fail to compile and must be updated by hand.
The semantic change makes it difficult for the fix tool to update automatically.

### The os package

The `Time` function has been removed; callers should use
the [`Time`](/pkg/time/#Time) type from the
`time` package.

The `Exec` function has been removed; callers should use
`Exec` from the `syscall` package, where available.

The `ShellExpand` function has been renamed to [`ExpandEnv`](/pkg/os/#ExpandEnv).

The [`NewFile`](/pkg/os/#NewFile) function
now takes a `uintptr` fd, instead of an `int`.
The [`Fd`](/pkg/os/#File.Fd) method on files now
also returns a `uintptr`.

There are no longer error constants such as `EINVAL`
in the `os` package, since the set of values varied with
the underlying operating system. There are new portable functions like
[`IsPermission`](/pkg/os/#IsPermission)
to test common error properties, plus a few new error values
with more Go-like names, such as
[`ErrPermission`](/pkg/os/#ErrPermission)
and
[`ErrNotExist`](/pkg/os/#ErrNotExist).

The `Getenverror` function has been removed. To distinguish
between a non-existent environment variable and an empty string,
use [`os.Environ`](/pkg/os/#Environ) or
[`syscall.Getenv`](/pkg/syscall/#Getenv).

The [`Process.Wait`](/pkg/os/#Process.Wait) method has
dropped its option argument and the associated constants are gone
from the package.
Also, the function `Wait` is gone; only the method of
the `Process` type persists.

The `Waitmsg` type returned by
[`Process.Wait`](/pkg/os/#Process.Wait)
has been replaced with a more portable
[`ProcessState`](/pkg/os/#ProcessState)
type with accessor methods to recover information about the
process.
Because of changes to `Wait`, the `ProcessState`
value always describes an exited process.
Portability concerns simplified the interface in other ways, but the values returned by the
[`ProcessState.Sys`](/pkg/os/#ProcessState.Sys) and
[`ProcessState.SysUsage`](/pkg/os/#ProcessState.SysUsage)
methods can be type-asserted to underlying system-specific data structures such as
[`syscall.WaitStatus`](/pkg/syscall/#WaitStatus) and
[`syscall.Rusage`](/pkg/syscall/#Rusage) on Unix.

_Updating_:
Running `go` `fix` will drop a zero argument to `Process.Wait`.
All other changes will be caught by the compiler and must be updated by hand.

#### The os.FileInfo type

Go 1 redefines the [`os.FileInfo`](/pkg/os/#FileInfo) type,
changing it from a struct to an interface:

	    type FileInfo interface {
	        Name() string       // base name of the file
	        Size() int64        // length in bytes
	        Mode() FileMode     // file mode bits
	        ModTime() time.Time // modification time
	        IsDir() bool        // abbreviation for Mode().IsDir()
	        Sys() interface{}   // underlying data source (can return nil)
	    }

The file mode information has been moved into a subtype called
[`os.FileMode`](/pkg/os/#FileMode),
a simple integer type with `IsDir`, `Perm`, and `String`
methods.

The system-specific details of file modes and properties such as (on Unix)
i-number have been removed from `FileInfo` altogether.
Instead, each operating system's `os` package provides an
implementation of the `FileInfo` interface, which
has a `Sys` method that returns the
system-specific representation of file metadata.
For instance, to discover the i-number of a file on a Unix system, unpack
the `FileInfo` like this:

	    fi, err := os.Stat("hello.go")
	    if err != nil {
	        log.Fatal(err)
	    }
	    // Check that it's a Unix file.
	    unixStat, ok := fi.Sys().(*syscall.Stat_t)
	    if !ok {
	        log.Fatal("hello.go: not a Unix file")
	    }
	    fmt.Printf("file i-number: %d\n", unixStat.Ino)

Assuming (which is unwise) that `"hello.go"` is a Unix file,
the i-number expression could be contracted to

	    fi.Sys().(*syscall.Stat_t).Ino

The vast majority of uses of `FileInfo` need only the methods
of the standard interface.

The `os` package no longer contains wrappers for the POSIX errors
such as `ENOENT`.
For the few programs that need to verify particular error conditions, there are
now the boolean functions
[`IsExist`](/pkg/os/#IsExist),
[`IsNotExist`](/pkg/os/#IsNotExist)
and
[`IsPermission`](/pkg/os/#IsPermission).

{{code "/doc/progs/go1.go" `/os\.Open/` `/}/`}}

_Updating_:
Running `go` `fix` will update code that uses the old equivalent of the current `os.FileInfo`
and `os.FileMode` API.
Code that needs system-specific file details will need to be updated by hand.
Code that uses the old POSIX error values from the `os` package
will fail to compile and will also need to be updated by hand.

### The os/signal package

The `os/signal` package in Go 1 replaces the
`Incoming` function, which returned a channel
that received all incoming signals,
with the selective `Notify` function, which asks
for delivery of specific signals on an existing channel.

_Updating_:
Code must be updated by hand.
A literal translation of

	c := signal.Incoming()

is

	c := make(chan os.Signal, 1)
	signal.Notify(c) // ask for all signals

but most code should list the specific signals it wants to handle instead:

	c := make(chan os.Signal, 1)
	signal.Notify(c, syscall.SIGHUP, syscall.SIGQUIT)

### The path/filepath package

In Go 1, the [`Walk`](/pkg/path/filepath/#Walk) function of the
`path/filepath` package
has been changed to take a function value of type
[`WalkFunc`](/pkg/path/filepath/#WalkFunc)
instead of a `Visitor` interface value.
`WalkFunc` unifies the handling of both files and directories.

	    type WalkFunc func(path string, info os.FileInfo, err error) error

The `WalkFunc` function will be called even for files or directories that could not be opened;
in such cases the error argument will describe the failure.
If a directory's contents are to be skipped,
the function should return the value [`filepath.SkipDir`](/pkg/path/filepath/#pkg-variables)

{{code "/doc/progs/go1.go" `/STARTWALK/` `/ENDWALK/`}}

_Updating_:
The change simplifies most code but has subtle consequences, so affected programs
will need to be updated by hand.
The compiler will catch code using the old interface.

### The regexp package

The [`regexp`](/pkg/regexp/) package has been rewritten.
It has the same interface but the specification of the regular expressions
it supports has changed from the old "egrep" form to that of
[RE2](https://code.google.com/p/re2/).

_Updating_:
Code that uses the package should have its regular expressions checked by hand.

### The runtime package

In Go 1, much of the API exported by package
`runtime` has been removed in favor of
functionality provided by other packages.
Code using the `runtime.Type` interface
or its specific concrete type implementations should
now use package [`reflect`](/pkg/reflect/).
Code using `runtime.Semacquire` or `runtime.Semrelease`
should use channels or the abstractions in package [`sync`](/pkg/sync/).
The `runtime.Alloc`, `runtime.Free`,
and `runtime.Lookup` functions, an unsafe API created for
debugging the memory allocator, have no replacement.

Before, `runtime.MemStats` was a global variable holding
statistics about memory allocation, and calls to `runtime.UpdateMemStats`
ensured that it was up to date.
In Go 1, `runtime.MemStats` is a struct type, and code should use
[`runtime.ReadMemStats`](/pkg/runtime/#ReadMemStats)
to obtain the current statistics.

The package adds a new function,
[`runtime.NumCPU`](/pkg/runtime/#NumCPU), that returns the number of CPUs available
for parallel execution, as reported by the operating system kernel.
Its value can inform the setting of `GOMAXPROCS`.
The `runtime.Cgocalls` and `runtime.Goroutines` functions
have been renamed to `runtime.NumCgoCall` and `runtime.NumGoroutine`.

_Updating_:
Running `go` `fix` will update code for the function renamings.
Other code will need to be updated by hand.

### The strconv package

In Go 1, the
[`strconv`](/pkg/strconv/)
package has been significantly reworked to make it more Go-like and less C-like,
although `Atoi` lives on (it's similar to
`int(ParseInt(x, 10, 0))`, as does
`Itoa(x)` (`FormatInt(int64(x), 10)`).
There are also new variants of some of the functions that append to byte slices rather than
return strings, to allow control over allocation.

This table summarizes the renamings; see the
[package documentation](/pkg/strconv/)
for full details.

Old call
New call

Atob(x) ParseBool(x)

Atof32(x) ParseFloat(x, 32)§

Atof64(x) ParseFloat(x, 64)

AtofN(x, n) ParseFloat(x, n)

Atoi(x) Atoi(x)

Atoi(x) ParseInt(x, 10, 0)§

Atoi64(x) ParseInt(x, 10, 64)

Atoui(x) ParseUint(x, 10, 0)§

Atoui64(x) ParseUint(x, 10, 64)

Btoi64(x, b) ParseInt(x, b, 64)

Btoui64(x, b) ParseUint(x, b, 64)

Btoa(x) FormatBool(x)

Ftoa32(x, f, p) FormatFloat(float64(x), f, p, 32)

Ftoa64(x, f, p) FormatFloat(x, f, p, 64)

FtoaN(x, f, p, n) FormatFloat(x, f, p, n)

Itoa(x) Itoa(x)

Itoa(x) FormatInt(int64(x), 10)

Itoa64(x) FormatInt(x, 10)

Itob(x, b) FormatInt(int64(x), b)

Itob64(x, b) FormatInt(x, b)

Uitoa(x) FormatUint(uint64(x), 10)

Uitoa64(x) FormatUint(x, 10)

Uitob(x, b) FormatUint(uint64(x), b)

Uitob64(x, b) FormatUint(x, b)

_Updating_:
Running `go` `fix` will update almost all code affected by the change.
\
§ `Atoi` persists but `Atoui` and `Atof32` do not, so
they may require
a cast that must be added by hand; the `go` `fix` tool will warn about it.

### The template packages

The `template` and `exp/template/html` packages have moved to
[`text/template`](/pkg/text/template/) and
[`html/template`](/pkg/html/template/).
More significant, the interface to these packages has been simplified.
The template language is the same, but the concept of "template set" is gone
and the functions and methods of the packages have changed accordingly,
often by elimination.

Instead of sets, a `Template` object
may contain multiple named template definitions,
in effect constructing
name spaces for template invocation.
A template can invoke any other template associated with it, but only those
templates associated with it.
The simplest way to associate templates is to parse them together, something
made easier with the new structure of the packages.

_Updating_:
The imports will be updated by fix tool.
Single-template uses will be otherwise be largely unaffected.
Code that uses multiple templates in concert will need to be updated by hand.
The [examples](/pkg/text/template/#pkg-examples) in
the documentation for `text/template` can provide guidance.

### The testing package

The testing package has a type, `B`, passed as an argument to benchmark functions.
In Go 1, `B` has new methods, analogous to those of `T`, enabling
logging and failure reporting.

{{code "/doc/progs/go1.go" `/func.*Benchmark/` `/^}/`}}

_Updating_:
Existing code is unaffected, although benchmarks that use `println`
or `panic` should be updated to use the new methods.

### The testing/script package

The testing/script package has been deleted. It was a dreg.

_Updating_:
No code is likely to be affected.

### The unsafe package

In Go 1, the functions
`unsafe.Typeof`, `unsafe.Reflect`,
`unsafe.Unreflect`, `unsafe.New`, and
`unsafe.NewArray` have been removed;
they duplicated safer functionality provided by
package [`reflect`](/pkg/reflect/).

_Updating_:
Code using these functions must be rewritten to use
package [`reflect`](/pkg/reflect/).
The changes to [encoding/gob](/change/2646dc956207) and the [protocol buffer library](https://code.google.com/p/goprotobuf/source/detail?r=5340ad310031)
may be helpful as examples.

### The url package

In Go 1 several fields from the [`url.URL`](/pkg/net/url/#URL) type
were removed or replaced.

The [`String`](/pkg/net/url/#URL.String) method now
predictably rebuilds an encoded URL string using all of `URL`'s
fields as necessary. The resulting string will also no longer have
passwords escaped.

The `Raw` field has been removed. In most cases the `String`
method may be used in its place.

The old `RawUserinfo` field is replaced by the `User`
field, of type [`*net.Userinfo`](/pkg/net/url/#Userinfo).
Values of this type may be created using the new [`net.User`](/pkg/net/url/#User)
and [`net.UserPassword`](/pkg/net/url/#UserPassword)
functions. The `EscapeUserinfo` and `UnescapeUserinfo`
functions are also gone.

The `RawAuthority` field has been removed. The same information is
available in the `Host` and `User` fields.

The `RawPath` field and the `EncodedPath` method have
been removed. The path information in rooted URLs (with a slash following the
schema) is now available only in decoded form in the `Path` field.
Occasionally, the encoded data may be required to obtain information that
was lost in the decoding process. These cases must be handled by accessing
the data the URL was built from.

URLs with non-rooted paths, such as `"mailto:dev@golang.org?subject=Hi"`,
are also handled differently. The `OpaquePath` boolean field has been
removed and a new `Opaque` string field introduced to hold the encoded
path for such URLs. In Go 1, the cited URL parses as:

	    URL{
	        Scheme: "mailto",
	        Opaque: "dev@golang.org",
	        RawQuery: "subject=Hi",
	    }

A new [`RequestURI`](/pkg/net/url/#URL.RequestURI) method was
added to `URL`.

The `ParseWithReference` function has been renamed to `ParseWithFragment`.

_Updating_:
Code that uses the old fields will fail to compile and must be updated by hand.
The semantic changes make it difficult for the fix tool to update automatically.

---
Source: The Go project, https://go.dev/doc/go1. Licence: BSD 3-Clause, text CC BY 4.0.
