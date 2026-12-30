# go command: Getting started with the go command

Finally, a quick tour of how to use the go command.
As mentioned above, the default `$GOPATH` on Unix is `$HOME/go`.
We'll store our programs there.
To use a different location, you can set `$GOPATH`;
see How to Write Go Code for details.

We first add some source code.  Suppose we want to use
the indexing library from the codesearch project along with a left-leaning
red-black tree.  We can install both with the "`go get`"
subcommand:

```go
$ go get github.com/google/codesearch/index
$ go get github.com/petar/GoLLRB/llrb
$
```

Both of these projects are now downloaded and installed into `$HOME/go`,
which contains the two directories
`src/github.com/google/codesearch/index/` and
`src/github.com/petar/GoLLRB/llrb/`, along with the compiled
packages (in `pkg/`) for those libraries and their dependencies.

Because we used version control systems (Mercurial and Git) to check
out the sources, the source tree also contains the other files in the
corresponding repositories, such as related packages. The "`go list`"
subcommand lists the import paths corresponding to its arguments, and
the pattern "`./...`" means start in the current directory
("`./`") and find all packages below that directory
("`...`"):

```go
$ cd $HOME/go/src
$ go list ./...
github.com/google/codesearch/cmd/cgrep
github.com/google/codesearch/cmd/cindex
github.com/google/codesearch/cmd/csearch
github.com/google/codesearch/index
github.com/google/codesearch/regexp
github.com/google/codesearch/sparse
github.com/petar/GoLLRB/example
github.com/petar/GoLLRB/llrb
$
```

We can also test those packages:

```go
$ go test ./...
?   	github.com/google/codesearch/cmd/cgrep	[no test files]
?   	github.com/google/codesearch/cmd/cindex	[no test files]
?   	github.com/google/codesearch/cmd/csearch	[no test files]
ok  	github.com/google/codesearch/index	0.203s
ok  	github.com/google/codesearch/regexp	0.017s
?   	github.com/google/codesearch/sparse	[no test files]
?       github.com/petar/GoLLRB/example          [no test files]
ok      github.com/petar/GoLLRB/llrb             0.231s
$
```

If a go subcommand is invoked with no paths listed, it operates on the
current directory:

```go
$ cd github.com/google/codesearch/regexp
$ go list
github.com/google/codesearch/regexp
$ go test -v
=== RUN   TestNstateEnc
--- PASS: TestNstateEnc (0.00s)
=== RUN   TestMatch
--- PASS: TestMatch (0.00s)
=== RUN   TestGrep
--- PASS: TestGrep (0.00s)
PASS
ok  	github.com/google/codesearch/regexp	0.018s
$ go install
$
```

That "`go install`" subcommand installs the latest copy of the
package into the pkg directory. Because the go command can analyze the
dependency graph, "`go install`" also installs any packages that
this package imports but that are out of date, recursively.

Notice that "`go install`" was able to determine the name of the
import path for the package in the current directory, because of the convention
for directory naming.  It would be a little more convenient if we could pick
the name of the directory where we kept source code, and we probably wouldn't
pick such a long name, but that ability would require additional configuration
and complexity in the tool. Typing an extra directory name or two is a small
price to pay for the increased simplicity and power.

---
Source: The Go project, https://go.dev/doc/articles/go_command. Licence: BSD 3-Clause, text CC BY 4.0.
