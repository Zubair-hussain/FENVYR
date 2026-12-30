# Installing Go from source: Fetch the repository

Change to the directory where you intend to install Go, and make sure
the `goroot` directory does not exist. Then clone the repository
and check out the latest release tag or release branch (`go1.22.0`, or `release-branch.go1.22`,
for example):

```go
$ git clone https://go.googlesource.com/go goroot
$ cd goroot
$ git checkout <tag>
```

Where `<tag>` is the version string of the release.

Go will be installed in the directory where it is checked out. For example,
if Go is checked out in `$HOME/goroot`, executables will be installed
in `$HOME/goroot/bin`. The directory may have any name, but note
that if Go is checked out in `$HOME/go`, it will conflict with
the default location of `$GOPATH`.
See `GOPATH` below.

Reminder: If you opted to also compile the bootstrap binaries from source (in an
earlier section), you still need to `git clone` again at this point
(to checkout the latest `<tag>`), because you must keep your
go1.4 repository distinct.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
