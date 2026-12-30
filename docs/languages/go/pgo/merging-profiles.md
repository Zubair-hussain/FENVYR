# Profile-guided optimization: Merging profiles

The pprof tool can merge multiple profiles like this:

```
$ go tool pprof -proto a.pprof b.pprof > merged.pprof
```

This merge is effectively a straightforward sum of samples in the input, regardless of wall duration of the profile.
As a result, when profiling a small time slice of an application (e.g., a server that runs indefinitely), you likely want to ensure that all profiles have the same wall duration (i.e., all profiles are collected for 30s).
Otherwise, profiles with longer wall duration will be overrepresented in the merged profile.

---
Source: The Go project, https://go.dev/doc/pgo. Licence: BSD 3-Clause, text CC BY 4.0.
