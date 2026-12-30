# Installing Go from source: Install Go compiler binaries for bootstrap

The Go toolchain is written in Go. To build it, you need a Go compiler installed.
The scripts that do the initial build of the tools look for a "go" command
in `$PATH`, so as long as you have Go installed in your
system and configured in your `$PATH`, you are ready to build Go
from source.
Or if you prefer you can set `$GOROOT_BOOTSTRAP` to the
root of a Go installation to use to build the new Go toolchain;
`$GOROOT_BOOTSTRAP/bin/go` should be the go command to use.

The minimum version of Go required depends on the target version of Go:

- Go <= 1.4: a C toolchain.

- 1.5 <= Go <= 1.19: a Go 1.4 compiler.

- 1.20 <= Go <= 1.21: a Go 1.17 compiler.

- 1.22 <= Go <= 1.23: a Go 1.20 compiler.

- Going forward, Go version 1.N will require a Go 1.M compiler,
where M is N-2 rounded down to an even number. Example: Go 1.24 and 1.25 require Go 1.22.

There are four possible ways to obtain a bootstrap toolchain:

- Download a recent binary release of Go.

- Cross-compile a toolchain using a system with a working Go installation.

- Use gccgo.

- Compile a toolchain from Go 1.4, the last Go release with a compiler written in C.

These approaches are detailed below.

### Bootstrap toolchain from binary release

To use a binary release as a bootstrap toolchain, see
the downloads page or use any other
packaged Go distribution meeting the minimum version requirements.

### Bootstrap toolchain from cross-compiled source

To cross-compile a bootstrap toolchain from source, which is
necessary on systems Go 1.4 did not target (for
example, `linux/ppc64le`), install Go on a different system
and run bootstrap.bash.

When run as (for example)

```go
$ GOOS=linux GOARCH=ppc64 ./bootstrap.bash
```

`bootstrap.bash` cross-compiles a toolchain for that `GOOS/GOARCH`
combination, leaving the resulting tree in `../../go-${GOOS}-${GOARCH}-bootstrap`.
That tree can be copied to a machine of the given target type
and used as `GOROOT_BOOTSTRAP` to bootstrap a local build.

### Bootstrap toolchain using gccgo

To use gccgo as the bootstrap toolchain, you need to arrange
for `$GOROOT_BOOTSTRAP/bin/go` to be the go tool that comes
as part of gccgo 5. For example on Ubuntu Vivid:

```go
$ sudo apt-get install gccgo-5
$ sudo update-alternatives --set go /usr/bin/go-5
$ GOROOT_BOOTSTRAP=/usr ./make.bash
```

### Bootstrap toolchain from C source code

To build a bootstrap toolchain from C source code, use
either the git branch `release-branch.go1.4` or
go1.4-bootstrap-20171003.tar.gz,
which contains the Go 1.4 source code plus accumulated fixes
to keep the tools running on newer operating systems.
(Go 1.4 was the last distribution in which the toolchain was written in C.)
After unpacking the Go 1.4 source, `cd` to
the `src` subdirectory, set `CGO_ENABLED=0` in
the environment, and run `make.bash` (or,
on Windows, `make.bat`).

Once the Go 1.4 source has been unpacked into your GOROOT_BOOTSTRAP directory,
you must keep this git clone instance checked out to branch
`release-branch.go1.4`.  Specifically, do not attempt to reuse
this git clone in the later step named "Fetch the repository."  The go1.4
bootstrap toolchain must be able to properly traverse the go1.4 sources
that it assumes are present under this repository root.

Note that Go 1.4 does not run on all systems that later versions of Go do.
In particular, Go 1.4 does not support current versions of macOS.
On such systems, the bootstrap toolchain must be obtained using one of the other methods.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
