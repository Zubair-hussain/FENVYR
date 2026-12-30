# Coverage profiling support for integration tests: Frequently Asked Questions

1. [How can I request coverage instrumentation for all imported packages mentioned in my `go.mod` file](#gomodselect)
2. [Can I use `go build -cover` in GOPATH/GO111MODULE=off mode?](#gopathmode)
3. [If my program panics, will coverage data be written?](#panicprof)
4. [Will `-coverpkg=main` select my main package for profiling?](#mainpkg)

#### How can I request coverage instrumentation for all imported packages mentioned in my `go.mod` file

By default, `go build -cover` will instrument all main module packages
for coverage, but will not instrument imports outside the main module
(e.g. standard library packages or imports listed in `go.mod`).
One way to request instrumentation for all non-stdlib dependencies
is to feed the output of `go list` into `-coverpkg`.
Here is an example, again using
the [example program](/play/p/VSQJN8xkkf-?v=gotip) cited above:

```
$ go list -f '{{"{{if not .Standard}}{{.ImportPath}}{{end}}"}}' -deps . | paste -sd "," > pkgs.txt
$ go build -o myprogram.exe -coverpkg=`cat pkgs.txt` .
$ mkdir somedata
$ GOCOVERDIR=somedata ./myprogram.exe
$ go tool covdata percent -i=somedata
	golang.org/x/text/internal/tag	coverage: 78.4% of statements
	golang.org/x/text/language	coverage: 35.5% of statements
	mydomain.com	coverage: 100.0% of statements
	mydomain.com/greetings	coverage: 100.0% of statements
	rsc.io/quote	coverage: 25.0% of statements
	rsc.io/sampler	coverage: 86.7% of statements
$
```

#### Can I use `go build -cover` in GO111MODULE=off mode?

Yes, `go build -cover` does work with `GO111MODULE=off`.
When building a program in GO111MODULE=off mode, only the package specifically named as the target on the command line will be instrumented for profiling. Use the `-coverpkg` flag to include additional packages in the profile.

#### If my program panics, will coverage data be written?

Programs built with `go build -cover` will only write out complete profile
data at the end of execution if the program invokes `os.Exit()` or returns
normally from `main.main`.
If a program terminates in an unrecovered panic, or if the program hits a
fatal exception (such as a segmentation violation, divide by zero, etc),
profile data from statements executed during the run will be lost.

#### Will `-coverpkg=main` select my main package for profiling?

The `-coverpkg` flag accepts a list of import paths, not a list of package names. If you want to select your `main` package for coverage instrumention, please identify it by import path, not by name. Example (using [this example program](/play/p/VSQJN8xkkf-?v=gotip)):

```
$ go list -m
mydomain.com
$ go build -coverpkg=main -o oops.exe .
warning: no packages being built depend on matches for pattern main
$ go build -coverpkg=mydomain.com -o myprogram.exe .
$ mkdir somedata
$ GOCOVERDIR=somedata ./myprogram.exe
I say "Hello, world." and "see ya"
$ go tool covdata percent -i=somedata
	mydomain.com	coverage: 100.0% of statements
$
```

---
Source: The Go project, https://go.dev/doc/build-cover. Licence: BSD 3-Clause, text CC BY 4.0.
