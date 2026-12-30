# Profile-guided optimization: Can I use the same profile for different GOOS/GOARCH builds?

Yes.
The format of the profiles is equivalent across OS and architecture configurations, so they may be used across different configurations.
For example, a profile collected from a linux/arm64 binary may be used in a windows/amd64 build.

That said, the source stability caveats discussed [above](#autofdo) apply here as well.
Any source code that differs across these configurations will not be optimized.
For most applications, the vast majority of code is platform-independent, so degradation of this form is limited.

As a specific example, the internals of file handling in package `os` differ between Linux and Windows.
If these functions are hot in the Linux profile, the Windows equivalents will not get PGO optimizations because they do not match the profiles.

You may merge profiles of different GOOS/GOARCH builds. See the next question for the tradeoffs of doing so.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
