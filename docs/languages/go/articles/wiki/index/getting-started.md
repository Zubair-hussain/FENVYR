# Introduction: Getting Started

At present, you need to have a FreeBSD, Linux, macOS, or Windows machine to run Go.
We will use `$` to represent the command prompt.

Install Go (see the Installation Instructions).

Make a new directory for this tutorial inside your `GOPATH` and cd to it:

```go
$ mkdir gowiki
$ cd gowiki
```

Create a file named `wiki.go`, open it in your favorite editor, and
add the following lines:

```go
package main

import (
    "fmt"
    "os"
)
```

We import the `fmt` and `os` packages from the Go
standard library. Later, as we implement additional functionality, we will
add more packages to this `import` declaration.

---
Source: The Go project, https://go.dev/doc/articles/wiki/index. Licence: BSD 3-Clause, text CC BY 4.0.
