# Introduction to Go 1.18: Bootstrap

When building a Go release from source and `GOROOT_BOOTSTRAP`
is not set, previous versions of Go looked for a Go 1.4 or later bootstrap toolchain
in the directory `$HOME/go1.4` (`%HOMEDRIVE%%HOMEPATH%\go1.4` on Windows).
Go now looks first for `$HOME/go1.17` or `$HOME/sdk/go1.17`
before falling back to `$HOME/go1.4`.
We intend for Go 1.19 to require Go 1.17 or later for bootstrap,
and this change should make the transition smoother.
For more details, see [go.dev/issue/44505](/issue/44505).

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
