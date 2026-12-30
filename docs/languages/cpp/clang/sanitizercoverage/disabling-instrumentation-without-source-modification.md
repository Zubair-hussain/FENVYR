# SanitizerCoverage: Disabling instrumentation without source modification

It is sometimes useful to tell SanitizerCoverage to instrument only a subset of the
functions in your target without modifying source files.
With `-fsanitize-coverage-allowlist=allowlist.txt`
and `-fsanitize-coverage-ignorelist=blocklist.txt`,
you can specify such a subset through the combination of an allowlist and a blocklist.

SanitizerCoverage will only instrument functions that satisfy two conditions.
First, the function should belong to a source file with a path that is both allowlisted
and not blocklisted.
Second, the function should have a mangled name that is both allowlisted and not blocklisted.

The allowlist and blocklist format is similar to that of the sanitizer blocklist format.
The default allowlist will match every source file and every function.
The default blocklist will match no source file and no function.

A common use case is to have the allowlist list folders or source files for which you want
instrumentation and allow all function names, while the blocklist will opt out some specific
files or functions that the allowlist loosely allowed.

Here is an example allowlist:

```none
# Enable instrumentation for a whole folder
src:bar/*
# Enable instrumentation for a specific source file
src:foo/a.cpp
# Enable instrumentation for all functions in those files
fun:*
```

And an example blocklist:

```none
# Disable instrumentation for a specific source file that the allowlist allowed
src:bar/b.cpp
# Disable instrumentation for a specific function that the allowlist allowed
fun:*myFunc*
```

The use of `*` wildcards above is required because function names are matched after mangling.
Without the wildcards, one would have to write the whole mangled name.

Be careful that the paths of source files are matched exactly as they are provided on the clang
command line.
For example, the allowlist above would include file `bar/b.cpp` if the path was provided
exactly like this, but would it would fail to include it with other ways to refer to the same
file such as `./bar/b.cpp`, or `bar\b.cpp` on Windows.
So, please make sure to always double check that your lists are correctly applied.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
