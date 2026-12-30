# Setting up and using gccgo: Releases

The simplest way to install gccgo is to install a GCC binary release
built to include Go support. GCC binary releases are available from
various
websites and are typically included as part of GNU/Linux
distributions. We expect that most people who build these binaries
will include Go support.

The GCC 4.7.1 release and all later 4.7 releases include a complete
Go 1 compiler and libraries.

Due to timing, the GCC 4.8.0 and 4.8.1 releases are close to but not
identical to Go 1.1. The GCC 4.8.2 release includes a complete Go
1.1.2 implementation.

The GCC 4.9 releases include a complete Go 1.2 implementation.

The GCC 5 releases include a complete implementation of the Go 1.4
user libraries. The Go 1.4 runtime is not fully merged, but that
should not be visible to Go programs.

The GCC 6 releases include a complete implementation of the Go 1.6.1
user libraries. The Go 1.6 runtime is not fully merged, but that
should not be visible to Go programs.

The GCC 7 releases include a complete implementation of the Go 1.8.1
user libraries. As with earlier releases, the Go 1.8 runtime is not
fully merged, but that should not be visible to Go programs.

The GCC 8 releases include a complete implementation of the Go 1.10.1
release. The Go 1.10 runtime has now been fully merged into the GCC
development sources, and concurrent garbage collection is fully
supported.

The GCC 9 releases include a complete implementation of the Go 1.12.2
release.

The GCC 10 releases include a complete implementation of the Go 1.14.6
release.

The GCC 11 releases include a complete implementation of the Go 1.16.3
release.

The GCC 12 and 13 releases include a complete implementation of the Go
1.18 standard library. However, GCC does not yet include support for
generics.

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.
