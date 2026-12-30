# Source-based Code Coverage: Running the instrumented program

The next step is to run the instrumented program. When the program exits, it
will write a **raw profile** to the path specified by the `LLVM_PROFILE_FILE`
environment variable. If that variable does not exist, the profile is written
to `default.profraw` in the current directory of the program. If
`LLVM_PROFILE_FILE` specifies a path to a non-existent directory, the missing
directory structure will be created. Additionally, the following special
**pattern strings** are rewritten:

- "%p" expands out to the process ID.
- "%h" expands out to the hostname of the machine running the program.
- "%t" expands out to the value of the `TMPDIR` environment variable. On
  Darwin, this is typically set to a temporary scratch directory.
- "%Nm" expands out to the instrumented binary's signature. When this pattern
  is specified, the runtime creates a pool of N raw profiles which are used for
  on-line profile merging. The runtime takes care of selecting a raw profile
  from the pool, locking it, and updating it before the program exits. If N is
  not specified (i.e the pattern is "%m"), it's assumed that `N = 1`. The
  merge pool specifier can only occur once per filename pattern.
- "%b" expands out to the binary ID (build ID). It can be used with "%Nm" to
  avoid binary signature collisions. To use it, the program should be compiled
  with the build ID linker option (`--build-id` for GNU ld or LLD,
  `/build-id` for lld-link on Windows). Linux, Windows, and AIX are supported.
- "%c" expands out to nothing, but enables a mode in which profile counter
  updates are continuously synced to a file. This means that if the
  instrumented program crashes, or is killed by a signal, perfect coverage
  information can still be recovered. Continuous mode does not support value
  profiling for PGO, and is only supported on Darwin at the moment. Support for
  Linux may be mostly complete but requires testing, and support for Windows
  may require more extensive changes: please get involved if you are interested
  in porting this feature.

```console
# Step 2: Run the program.
% LLVM_PROFILE_FILE="foo.profraw" ./foo
```

Note that continuous mode is also used on Fuchsia where it's the only supported
mode, but the implementation is different. The Darwin and Linux implementation
relies on padding and the ability to map a file over the existing memory
mapping which is generally only available on POSIX systems and isn't suitable
for other platforms.

On Fuchsia, we rely on the ability to relocate counters at runtime using a
level of indirection. On every counter access, we add a bias to the counter
address. This bias is stored in `__llvm_profile_counter_bias` symbol that's
provided by the profile runtime and is initially set to zero, meaning no
relocation. The runtime can map the profile into memory at arbitrary locations,
and set bias to the offset between the original and the new counter location,
at which point every subsequent counter access will be to the new location,
which allows updating profile directly akin to the continuous mode.

The advantage of this approach is that it doesn't require any special OS support.
The disadvantage is the extra overhead due to additional instructions required
for each counter access (overhead both in terms of binary size and performance)
plus duplication of counters (i.e. one copy in the binary itself and another
copy that's mapped into memory). This implementation can be also enabled for
other platforms by passing the `-runtime-counter-relocation` option to the
backend during compilation.

For a program such as the [Lit](https://llvm.org/docs/CommandGuide/lit.html)
testing tool, which invokes other programs, it may be necessary to set
`LLVM_PROFILE_FILE` for each invocation. The pattern strings "%p" or "%Nm"
may help to avoid corruption due to concurrency. Note that "%p" is also a Lit
token and needs to be escaped as "%%p".

```console
% clang++ -fprofile-instr-generate -fcoverage-mapping -mllvm -runtime-counter-relocation foo.cc -o foo
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SourceBasedCodeCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
