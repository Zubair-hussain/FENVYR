# Introduction to Go 1.15: Tools

### Go command

The `GOPROXY` environment variable now supports skipping proxies
that return errors. Proxy URLs may now be separated with either commas
(`,`) or pipe characters (`|`). If a proxy URL is
followed by a comma, the `go` command will only try the next proxy
in the list after a 404 or 410 HTTP response. If a proxy URL is followed by a
pipe character, the `go` command will try the next proxy in the
list after any error. Note that the default value of `GOPROXY`
remains `https://proxy.golang.org,direct`, which does not fall
back to `direct` in case of errors.

#### `go` `test`

Changing the `-timeout` flag now invalidates cached test results. A
cached result for a test run with a long timeout will no longer count as
passing when `go` `test` is re-invoked with a short one.

#### Flag parsing

Various flag parsing issues in `go` `test` and
`go` `vet` have been fixed. Notably, flags specified
in `GOFLAGS` are handled more consistently, and
the `-outputdir` flag now interprets relative paths relative to the
working directory of the `go` command (rather than the working
directory of each individual test).

#### Module cache

The location of the module cache may now be set with
the `GOMODCACHE` environment variable. The default value of
`GOMODCACHE` is `GOPATH[0]/pkg/mod`, the location of the
module cache before this change.

A workaround is now available for Windows "Access is denied" errors in
`go` commands that access the module cache, caused by external
programs concurrently scanning the file system (see
[issue #36568](/issue/36568)). The workaround is
not enabled by default because it is not safe to use when Go versions lower
than 1.14.2 and 1.13.10 are running concurrently with the same module cache.
It can be enabled by explicitly setting the environment variable
`GODEBUG=modcacheunzipinplace=1`.

### Vet

#### New warning for string(x)

The vet tool now warns about conversions of the
form `string(x)` where `x` has an integer type
other than `rune` or `byte`.
Experience with Go has shown that many conversions of this form
erroneously assume that `string(x)` evaluates to the
string representation of the integer `x`.
It actually evaluates to a string containing the UTF-8 encoding of
the value of `x`.
For example, `string(9786)` does not evaluate to the
string `"9786"`; it evaluates to the
string `"\xe2\x98\xba"`, or `"☺"`.

Code that is using `string(x)` correctly can be rewritten
to `string(rune(x))`.
Or, in some cases, calling `utf8.EncodeRune(buf, x)` with
a suitable byte slice `buf` may be the right solution.
Other code should most likely use `strconv.Itoa`
or `fmt.Sprint`.

This new vet check is enabled by default when
using `go` `test`.

We are considering prohibiting the conversion in a future release of Go.
That is, the language would change to only
permit `string(x)` for integer `x` when the
type of `x` is `rune` or `byte`.
Such a language change would not be backward compatible.
We are using this vet check as a first trial step toward changing
the language.

#### New warning for impossible interface conversions

The vet tool now warns about type assertions from one interface type
to another interface type when the type assertion will always fail.
This will happen if both interface types implement a method with the
same name but with a different type signature.

There is no reason to write a type assertion that always fails, so
any code that triggers this vet check should be rewritten.

This new vet check is enabled by default when
using `go` `test`.

We are considering prohibiting impossible interface type assertions
in a future release of Go.
Such a language change would not be backward compatible.
We are using this vet check as a first trial step toward changing
the language.

---
Source: The Go project, https://go.dev/doc/go1.15. Licence: BSD 3-Clause, text CC BY 4.0.
