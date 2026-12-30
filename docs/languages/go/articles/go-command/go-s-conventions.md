# go command: Go's conventions

The `go` command requires that code adheres to a few key,
well-established conventions.

First, the import path is derived in a known way from the URL of the
source code.  For Bitbucket, GitHub, Google Code, and Launchpad, the
root directory of the repository is identified by the repository's
main URL, without the `https://` prefix.  Subdirectories are named by
adding to that path.
For example, the source code of the Google logging package `glog`
is obtained by running

```go
git clone https://github.com/golang/glog
```

and thus the import path of the
glog
package is "`github.com/golang/glog`".

These paths are on the long side, but in exchange we get an
automatically managed name space for import paths and the ability for
a tool like the go command to look at an unfamiliar import path and
deduce where to obtain the source code.

Second, the place to store sources in the local file system is derived
in a known way from the import path, specifically
`$GOPATH/src/<import-path>`.
If unset, `$GOPATH` defaults to a subdirectory
named `go` in the user's home directory.
If `$GOPATH` is set to a list of paths, the go command tries
`<dir>/src/<import-path>` for each of the directories in
that list.

Each of those trees contains, by convention, a top-level directory named
"`bin`", for holding compiled executables, and a top-level directory
named "`pkg`", for holding compiled packages that can be imported,
and the "`src`" directory, for holding package source files.
Imposing this structure lets us keep each of these directory trees
self-contained: the compiled form and the sources are always near each
other.

These naming conventions also let us work in the reverse direction,
from a directory name to its import path. This mapping is important
for many of the go command's subcommands, as we'll see below.

Third, each directory in a source tree corresponds to a single
package. By restricting a directory to a single package, we don't have
to create hybrid import paths that specify first the directory and
then the package within that directory.  Also, most file management
tools and UIs work on  directories as fundamental units.  Tying the
fundamental Go unit—the package—to file system structure means
that file system tools become Go package tools.  Copying, moving, or
deleting a package corresponds to copying, moving, or deleting a
directory.

Fourth, each package is built using only the information present in
the source files.  This makes it much more likely that the tool will
be able to adapt to changing build environments and conditions. For
example, if we allowed extra configuration such as compiler flags or
command line recipes, then that configuration would need to be updated
each time the build tools changed; it would also be inherently tied
to the use of a specific toolchain.

---
Source: The Go project, https://go.dev/doc/articles/go_command. Licence: BSD 3-Clause, text CC BY 4.0.
