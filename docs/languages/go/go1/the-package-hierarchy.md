# Introduction to Go 1: The package hierarchy

Go 1 addresses many deficiencies in the old standard library and
cleans up a number of packages, making them more internally consistent
and portable.

This section describes how the packages have been rearranged in Go 1.
Some have moved, some have been renamed, some have been deleted.
New packages are described in later sections.

### The package hierarchy

Go 1 has a rearranged package hierarchy that groups related items
into subdirectories. For instance, `utf8` and
`utf16` now occupy subdirectories of `unicode`.
Also, [some packages](#subrepo) have moved into
subrepositories of
[`code.google.com/p/go`](https://code.google.com/p/go)
while [others](#deleted) have been deleted outright.

Old path
New path

asn1 encoding/asn1

csv encoding/csv

gob encoding/gob

json encoding/json

xml encoding/xml

exp/template/html html/template

big math/big

cmath math/cmplx

rand math/rand

http net/http

http/cgi net/http/cgi

http/fcgi net/http/fcgi

http/httptest net/http/httptest

http/pprof net/http/pprof

mail net/mail

rpc net/rpc

rpc/jsonrpc net/rpc/jsonrpc

smtp net/smtp

url net/url

exec os/exec

scanner text/scanner

tabwriter text/tabwriter

template text/template

template/parse text/template/parse

utf8 unicode/utf8

utf16 unicode/utf16

Note that the package names for the old `cmath` and
`exp/template/html` packages have changed to `cmplx`
and `template`.

_Updating_:
Running `go` `fix` will update all imports and package renames for packages that
remain inside the standard repository. Programs that import packages
that are no longer in the standard repository will need to be edited
by hand.

### The package tree exp

Because they are not standardized, the packages under the `exp` directory will not be available in the
standard Go 1 release distributions, although they will be available in source code form
in [the repository](https://code.google.com/p/go/) for
developers who wish to use them.

Several packages have moved under `exp` at the time of Go 1's release:

  - `ebnf`
  - `html`†
  - `go/types`

(†The `EscapeString` and `UnescapeString` types remain
in package `html`.)

All these packages are available under the same names, with the prefix `exp/`: `exp/ebnf` etc.

Also, the `utf8.String` type has been moved to its own package, `exp/utf8string`.

Finally, the `gotype` command now resides in `exp/gotype`, while
`ebnflint` is now in `exp/ebnflint`.
If they are installed, they now reside in `$GOROOT/bin/tool`.

_Updating_:
Code that uses packages in `exp` will need to be updated by hand,
or else compiled from an installation that has `exp` available.
The `go` `fix` tool or the compiler will complain about such uses.

### The package tree old

Because they are deprecated, the packages under the `old` directory will not be available in the
standard Go 1 release distributions, although they will be available in source code form for
developers who wish to use them.

The packages in their new locations are:

  - `old/netchan`

_Updating_:
Code that uses packages now in `old` will need to be updated by hand,
or else compiled from an installation that has `old` available.
The `go` `fix` tool will warn about such uses.

### Deleted packages

Go 1 deletes several packages outright:

  - `container/vector`
  - `exp/datafmt`
  - `go/typechecker`
  - `old/regexp`
  - `old/template`
  - `try`

and also the command `gotry`.

_Updating_:
Code that uses `container/vector` should be updated to use
slices directly. See
[the Go
Language Community Wiki](https://code.google.com/p/go-wiki/wiki/SliceTricks) for some suggestions.
Code that uses the other packages (there should be almost zero) will need to be rethought.

### Packages moving to subrepositories

Go 1 has moved a number of packages into other repositories, usually sub-repositories of
[the main Go repository](https://code.google.com/p/go/).
This table lists the old and new import paths:

Old
New

crypto/bcrypt code.google.com/p/go.crypto/bcrypt

crypto/blowfish code.google.com/p/go.crypto/blowfish

crypto/cast5 code.google.com/p/go.crypto/cast5

crypto/md4 code.google.com/p/go.crypto/md4

crypto/ocsp code.google.com/p/go.crypto/ocsp

crypto/openpgp code.google.com/p/go.crypto/openpgp

crypto/openpgp/armor code.google.com/p/go.crypto/openpgp/armor

crypto/openpgp/elgamal code.google.com/p/go.crypto/openpgp/elgamal

crypto/openpgp/errors code.google.com/p/go.crypto/openpgp/errors

crypto/openpgp/packet code.google.com/p/go.crypto/openpgp/packet

crypto/openpgp/s2k code.google.com/p/go.crypto/openpgp/s2k

crypto/ripemd160 code.google.com/p/go.crypto/ripemd160

crypto/twofish code.google.com/p/go.crypto/twofish

crypto/xtea code.google.com/p/go.crypto/xtea

exp/ssh code.google.com/p/go.crypto/ssh

image/bmp code.google.com/p/go.image/bmp

image/tiff code.google.com/p/go.image/tiff

net/dict code.google.com/p/go.net/dict

net/websocket code.google.com/p/go.net/websocket

exp/spdy code.google.com/p/go.net/spdy

encoding/git85 code.google.com/p/go.codereview/git85

patch code.google.com/p/go.codereview/patch

exp/wingui code.google.com/p/gowingui

_Updating_:
Running `go` `fix` will update imports of these packages to use the new import paths.
Installations that depend on these packages will need to install them using
a `go get` command.

---
Source: The Go project, https://go.dev/doc/go1. Licence: BSD 3-Clause, text CC BY 4.0.
