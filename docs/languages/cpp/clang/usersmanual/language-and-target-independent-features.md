# Clang Compiler User's Manual: Language and Target-Independent Features

### Freestanding Builds

Passing the `-ffreestanding` flag causes Clang to build for a freestanding
(rather than a hosted) environment. The flag has the following effects:

- the `__STDC_HOSTED__` predefined macro will expand to `0`,
- builtin functions are disabled by default (`-fno-builtins`),
- unwind tables are disabled by default
  (`fno-asynchronous-unwind-tables -fno-unwind-tables`), and
- does not treat the global `main` function as a special function.

An implementation of the following runtime library functions must always be
provided with the usual semantics, as Clang will generate calls to them:

- `memcpy`,
- `memmove`, and
- `memset`.

Clang does not, by itself, provide a full "conforming freestanding
implementation". If you wish to have a conforming freestanding implementation,
you must provide a freestanding C library. While Clang provides some of the
required header files, it does not provide all of them, nor any library
implementations.

Conversely, when `-ffreestanding` is specified, Clang does not require you to
provide a conforming freestanding implementation library. Clang will not make
any assumptions as to the availability or semantics of standard-library
functions other than those mentioned above.

### Controlling Errors and Warnings

Clang provides a number of ways to control which code constructs cause
it to emit errors and warning messages, and how they are displayed to
the console.

#### Controlling How Clang Displays Diagnostics

When Clang emits a diagnostic, it includes rich information in the
output, and gives you fine-grain control over which information is
printed. Clang has the ability to print this information, and these are
the options that control it:

1. A file/line/column indicator that shows exactly where the diagnostic
   occurs in your code \[`-fshow-column`,
   `-fshow-source-location`\].
2. A categorization of the diagnostic as a note, warning, error, or
   fatal error.
3. A text string that describes what the problem is.
4. An option that indicates how to control the diagnostic (for
   diagnostics that support it)
   \[`-fdiagnostics-show-option`\].
5. A `high-level category` for the diagnostic
   for clients that want to group diagnostics by class (for diagnostics
   that support it)
   \[`-fdiagnostics-show-category`\].
6. The line of source code that the issue occurs on, along with a caret
   and ranges that indicate the important locations
   \[`-fcaret-diagnostics`\].
7. "FixIt" information, which is a concise explanation of how to fix the
   problem (when Clang is certain it knows)
   \[`-fdiagnostics-fixit-info`\].
8. A machine-parsable representation of the ranges involved (off by
   default)
   \[`-fdiagnostics-print-source-range-info`\].

For more information please see `Formatting of
Diagnostics`.

#### Diagnostic Mappings

All diagnostics are mapped into one of these 6 classes:

- Ignored
- Note
- Remark
- Warning
- Error
- Fatal

#### Diagnostic Categories

Though not shown by default, diagnostics may each be associated with a
high-level category. This category is intended to make it possible to
triage builds that produce a large number of errors or warnings in a
grouped way.

Categories are not shown by default, but they can be turned on with the
`-fdiagnostics-show-category` option.
When set to "`name`", the category is printed textually in the
diagnostic output. When it is set to "`id`", a category number is
printed. The mapping of category names to category id's can be obtained
by running '`clang   --print-diagnostic-categories`'.

#### Controlling Diagnostics via Command Line Flags

TODO: -W flags, -pedantic, etc

#### Controlling Diagnostics via Pragmas

Clang can also control what diagnostics are enabled through the use of
pragmas in the source code. This is useful for turning off specific
warnings in a section of source code. Clang supports GCC's pragma for
compatibility with existing source code, so `#pragma GCC diagnostic`
and `#pragma clang diagnostic` are synonyms for Clang. GCC will ignore
`#pragma clang diagnostic`, though.

The pragma may control any warning that can be used from the command
line. Warnings may be set to ignored, warning, error, or fatal. The
following example code will tell Clang or GCC to ignore the `-Wall`
warnings:

```c
#pragma GCC diagnostic ignored "-Wall"
```

Clang also allows you to push and pop the current warning state. This is
particularly useful when writing a header file that will be compiled by
other people, because you don't know what warning flags they build with.

In the example below, `-Wextra-tokens` is ignored for only a single line
of code, after which the diagnostics return to whatever state had previously
existed.

```c
#if foo
#endif foo // warning: extra tokens at end of #endif directive

#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wextra-tokens"

#if foo
#endif foo // no warning

#pragma GCC diagnostic pop
```

The push and pop pragmas will save and restore the full diagnostic state
of the compiler, regardless of how it was set. It should be noted that while Clang
supports the GCC pragma, Clang and GCC do not support the exact same set
of warnings, so even when using GCC-compatible #pragmas there is no
guarantee that they will have identical behaviour on both compilers.

Clang also doesn't yet support GCC behavior for `#pragma diagnostic pop`
that doesn't have a corresponding `#pragma diagnostic push`. In this case,
GCC pretends that there is a `#pragma diagnostic push` at the very beginning
of the source file, so "unpaired" `#pragma diagnostic pop` matches that
implicit push. This makes a difference for `#pragma GCC diagnostic ignored`
which are not guarded by push and pop. Refer to
[GCC documentation](https://gcc.gnu.org/onlinedocs/gcc/Diagnostic-Pragmas.html)
for details.

Like GCC, Clang accepts `ignored`, `warning`, `error`, and `fatal`
severity levels. They can be used to change severity of a particular diagnostic
for a region of source file. A notable difference from GCC is that diagnostic
not enabled via command line arguments can't be enabled this way yet.

Some diagnostics associated with a `-W` flag have the error severity by
default. They can be ignored or downgraded to warnings:

```cpp
// C only
#pragma GCC diagnostic warning "-Wimplicit-function-declaration"
int main(void) { puts(""); }
```

In addition to controlling warnings and errors generated by the compiler, it is
possible to generate custom warning and error messages through the following
pragmas:

```c
// The following will produce warning messages
#pragma message "some diagnostic message"
#pragma GCC warning "TODO: replace deprecated feature"

// The following will produce an error message
#pragma GCC error "Not supported"
```

These pragmas operate similarly to the `#warning` and `#error` preprocessor
directives, except that they may also be embedded into preprocessor macros via
the C99 `_Pragma` operator, for example:

```c
#define STR(X) #X
#define DEFER(M,...) M(__VA_ARGS__)
#define CUSTOM_ERROR(X) _Pragma(STR(GCC error(X " at line " DEFER(STR,__LINE__))))

CUSTOM_ERROR("Feature not available");
```

#### Controlling Diagnostics in System Headers

Warnings are suppressed when they occur in system headers. By default,
an included file is treated as a system header if it is found in an
include path specified by `-isystem`, but this can be overridden in
several ways.

The `system_header` pragma can be used to mark the current file as
being a system header. No warnings will be produced from the location of
the pragma onwards within the same file.

```c
#if foo
#endif foo // warning: extra tokens at end of #endif directive

#pragma clang system_header

#if foo
#endif foo // no warning
```

The `--system-header-prefix=` and `--no-system-header-prefix=`
command-line arguments can be used to override whether subsets of an include
path are treated as system headers. When the name in a `#include` directive
is found within a header search path and starts with a system prefix, the
header is treated as a system header. The last prefix on the
command-line which matches the specified header name takes precedence.
For instance:

```console
$ clang -Ifoo -isystem bar --system-header-prefix=x/ \
    --no-system-header-prefix=x/y/
```

Here, `#include "x/a.h"` is treated as including a system header, even
if the header is found in `foo`, and `#include "x/y/b.h"` is treated
as not including a system header, even if the header is found in
`bar`.

A `#include` directive which finds a file relative to the current
directory is treated as including a system header if the including file
is treated as a system header.

#### Controlling Deprecation Diagnostics in Clang-Provided C Runtime Headers

Clang is responsible for providing some of the C runtime headers that cannot be
provided by a platform CRT, such as implementation limits or when compiling in
freestanding mode. Define the `_CLANG_DISABLE_CRT_DEPRECATION_WARNINGS` macro
prior to including such a C runtime header to disable the deprecation warnings.
Note that the C Standard Library headers are allowed to transitively include
other standard library headers (see 7.1.2p5), and so the most appropriate use
of this macro is to set it within the build system using `-D` or before any
include directives in the translation unit.

```c
#define _CLANG_DISABLE_CRT_DEPRECATION_WARNINGS
#include <stdint.h>    // Clang CRT deprecation warnings are disabled.
#include <stdatomic.h> // Clang CRT deprecation warnings are disabled.
```

#### Enabling All Diagnostics

In addition to the traditional `-W` flags, one can enable **all** diagnostics
by passing `-Weverything`. This works as expected with
`-Werror`, and also includes the warnings from `-pedantic`. Some
diagnostics contradict each other, therefore, users of `-Weverything`
often disable many diagnostics such as `-Wno-c++98-compat` and `-Wno-c++-compat`
because they contradict recent C++ standards.

Since `-Weverything` enables every diagnostic, we generally don't
recommend using it. `-Wall` `-Wextra` are a better choice for most projects.
Using `-Weverything` means that updating your compiler is more difficult
because you're exposed to experimental diagnostics which might be of lower
quality than the default ones. If you do use `-Weverything` then we
advise that you address all new compiler diagnostics as they get added to Clang,
either by fixing everything they find or explicitly disabling that diagnostic
with its corresponding `Wno-` option.

Note that when combined with `-w` (which disables all warnings),
disabling all warnings wins.

#### Controlling Diagnostics via Suppression Mappings

Warning suppression mappings enable users to suppress Clang's diagnostics at a
per-file granularity. This allows enforcing diagnostics in specific parts of the
project even if there are violations in some headers.

```console
$ cat mappings.txt
[unused]
src:foo/*

$ clang --warning-suppression-mappings=mapping.txt -Wunused foo/bar.cc
# This compilation won't emit any unused findings for sources under foo/
# directory. But it'll still complain for all the other sources, e.g:
$ cat foo/bar.cc
#include "dir/include.h" // Clang flags unused declarations here.
#include "foo/include.h" // but unused warnings under this source are omitted.
#include "next_to_bar_cc.h" // as are unused warnings from this header file.
// Further, unused warnings in the remainder of bar.cc are also omitted.
```

See `WarningSuppressionMappings` for details about the file format and
functionality.

#### Controlling Static Analyzer Diagnostics

While not strictly part of the compiler, the diagnostics from Clang's
[static analyzer](https://clang-analyzer.llvm.org) can also be
influenced by the user via changes to the source code. See the available
`annotations` and the analyzer's
`FAQ page` for more information.

### Precompiled Headers

[Precompiled headers](https://en.wikipedia.org/wiki/Precompiled_header)
are a general approach employed by many compilers to reduce compilation
time. The underlying motivation of the approach is that it is common for
the same (and often large) header files to be included by multiple
source files. Consequently, compile times can often be greatly improved
by caching some of the (redundant) work done by a compiler to process
headers. Precompiled header files, which represent one of many ways to
implement this optimization, are literally files that represent an
on-disk cache that contains the vital information necessary to reduce
some of the work needed to process a corresponding header file. While
details of precompiled headers vary between compilers, precompiled
headers have been shown to be highly effective at speeding up program
compilation on systems with very large system headers (e.g., macOS).

#### Generating a PCH File

To generate a PCH file, compile the header with `-c`, using `-x <language>-header` if the file extension does not identify it as a header.
This mirrors the interface in GCC for generating PCH files:

```console
$ gcc -c -x c-header test.h -o test.h.gch
$ clang -c -x c-header test.h -o test.h.pch
```

#### Using a PCH File

A PCH file can then be used as a prefix header when a `-include-pch`
option is passed to `clang`:

```console
$ clang -include-pch test.h.pch test.c -o test
```

The `clang` driver will check if the PCH file `test.h.pch` is
available; if so, the contents of `test.h` (and the files it includes)
will be processed from the PCH file. Otherwise, Clang will report an error.

**Note:** Clang does *not* automatically use PCH files for headers that are directly
included within a source file or indirectly via `-include`.
For example:

```console
$ clang -c -x c-header test.h -o test.h.pch
$ cat test.c
#include "test.h"
$ clang test.c -o test
```

In this example, `clang` will not automatically use the PCH file for
`test.h` since `test.h` was included directly in the source file and not
specified on the command line using `-include-pch`.

#### Ignoring a PCH File

To ignore PCH options, pass `-ignore-pch` to `clang`:

```console
$ clang -c -x c-header test.h -ignore-pch -o test.h.pch
$ clang -include-pch test.h.pch -ignore-pch test.c -o test
```

This option disables precompiled headers, overrides -emit-pch and -include-pch.
test.h.pch is not generated and not used as a prefix header.

#### Working-Directory-Relative PCH Files

The `-fpch-base-dir-is-cwd` option serializes precompiled header input paths
relative to the current working directory. This allows a build tree containing
the PCH and its inputs to be moved, provided that the PCH is consumed from the
corresponding working directory and the inputs retain the same relative layout.
Paths outside the working directory remain absolute.

Unlike `--relocatable-pch`, this option does not store a base directory or re-root
paths using `-isysroot` when loading the PCH. The option is only needed when
building the PCH and cannot be combined with `--relocatable-pch`.

#### Relocatable PCH Files

It is sometimes necessary to build a precompiled header from headers
that are not yet in their final, installed locations. For example, one
might build a precompiled header within the build tree that is then
meant to be installed alongside the headers. Clang permits the creation
of "relocatable" precompiled headers, which are built with a given path
(into the build directory) and can later be used from an installed
location.

To build a relocatable precompiled header, place your headers into a
subdirectory whose structure mimics the installed location. For example,
if you want to build a precompiled header for the header `mylib.h`
that will be installed into `/usr/include`, create a subdirectory
`build/usr/include` and place the header `mylib.h` into that
subdirectory. If `mylib.h` depends on other headers, then they can be
stored within `build/usr/include` in a way that mimics the installed
location.

Building a relocatable precompiled header requires two additional
arguments. First, pass the `--relocatable-pch` flag to indicate that
the resulting PCH file should be relocatable. Second, pass
`-isysroot /path/to/build`, which makes all includes for your library
relative to the build directory. For example:

```console
# clang -c -x c-header --relocatable-pch -isysroot /path/to/build /path/to/build/mylib.h -o mylib.h.pch
```

When loading the relocatable PCH file, the various headers used in the
PCH file are found from the system header root. For example, `mylib.h`
can be found in `/usr/include/mylib.h`. If the headers are installed
in some other system root, the `-isysroot` option can be used provide
a different system root from which the headers will be based. For
example, `-isysroot /Developer/SDKs/MacOSX10.4u.sdk` will look for
`mylib.h` in `/Developer/SDKs/MacOSX10.4u.sdk/usr/include/mylib.h`.

Relocatable precompiled headers are intended to be used in a limited
number of cases where the compilation environment is tightly controlled
and the precompiled header cannot be generated after headers have been
installed.

### Controlling Floating Point Behavior

Clang provides a number of ways to control floating point behavior, including
with command line options and source pragmas. This section
describes the various floating point semantic modes and the corresponding options.

| Mode                    | Values                                             |        |
| ----------------------- | -------------------------------------------------- | ------ |
| ffp-exception-behavior  | {ignore, strict, maytrap}                          |        |
| fenv_access             | {off, on}                                          | (none) |
| frounding-math          | {dynamic, tonearest, downward, upward, towardzero} |        |
| ffp-contract            | {on, off, fast, fast-honor-pragmas}                |        |
| fdenormal-fp-math       | {IEEE, PreserveSign, PositiveZero}                 |        |
| fdenormal-fp-math-fp32  | {IEEE, PreserveSign, PositiveZero}                 |        |
| fmath-errno             | {on, off}                                          |        |
| fhonor-nans             | {on, off}                                          |        |
| fhonor-infinities       | {on, off}                                          |        |
| fsigned-zeros           | {on, off}                                          |        |
| freciprocal-math        | {on, off}                                          |        |
| fallow-approximate-fns  | {on, off}                                          |        |
| fassociative-math       | {on, off}                                          |        |
| fcomplex-arithmetic     | {basic, improved, full, promoted}                  |        |

This table describes the option settings that correspond to the three
floating point semantic models: precise (the default), strict, and fast.

| Mode                  | Precise   | Strict  | Fast      | Aggressive |
| --------------------- | --------- | ------- | --------- | ---------- |
| except_behavior       | ignore    | strict  | ignore    | ignore     |
| fenv_access           | off       | on      | off       | off        |
| rounding_mode         | tonearest | dynamic | tonearest | tonearest  |
| contract              | on        | off     | fast      | fast       |
| support_math_errno    | on        | on      | off       | off        |
| no_honor_nans         | off       | off     | off       | on         |
| no_honor_infinities   | off       | off     | off       | on         |
| no_signed_zeros       | off       | off     | on        | on         |
| allow_reciprocal      | off       | off     | on        | on         |
| allow_approximate_fns | off       | off     | on        | on         |
| allow_reassociation   | off       | off     | on        | on         |
| complex_arithmetic    | full      | full    | promoted  | basic      |

The `-ffp-model` option does not modify the `fdenormal-fp-math`
setting, but it does have an impact on whether `crtfastmath.o` is
linked. Because linking `crtfastmath.o` has a global effect on the
program, and because the global denormal handling can be changed in
other ways, the state of `fdenormal-fp-math` handling cannot
be assumed in any function based on fp-model. See `crtfastmath.o`
for more details.

**`-ffast-math`**

Enable fast-math mode.  This option lets the
compiler make aggressive, potentially-lossy assumptions about
floating-point math.  These include:

* Floating-point math obeys regular algebraic rules for real numbers (e.g.
  `+` and `*` are associative, `x/y == x * (1/y)`, and
  `(a + b) * c == a * c + b * c)`,
* No `NaN` or infinite values will be operands or results of
  floating-point operations,
* `+0` and `-0` may be treated as interchangeable.

`-ffast-math` also defines the `__FAST_MATH__` preprocessor
macro. Some math libraries recognize this macro and change their behavior.
With the exception of `-ffp-contract=fast`, using any of the options
below to disable any of the individual optimizations in `-ffast-math`
will cause `__FAST_MATH__` to no longer be set.
`-ffast-math` enables `-fcx-limited-range`.

This option implies:

* `-fno-honor-infinities`

* `-fno-honor-nans`

* `-fapprox-func`

* `-fno-math-errno`

* `-ffinite-math-only`

* `-fassociative-math`

* `-freciprocal-math`

* `-fno-signed-zeros`

* `-fno-trapping-math`

* `-fno-rounding-math`

* `-ffp-contract=fast`

Note: `-ffast-math` causes `crtfastmath.o` to be linked with code unless
`-shared` or `-mno-daz-ftz` is present. See
`crtfastmath.o` for more details.

**`-fno-fast-math`**

Disable fast-math mode.  This option disables unsafe floating-point
optimizations by preventing the compiler from making any transformations that
could affect the results.

This option implies:

* `-fhonor-infinities`

* `-fhonor-nans`

* `-fno-approx-func`

* `-fno-finite-math-only`

* `-fno-associative-math`

* `-fno-reciprocal-math`

* `-fsigned-zeros`

* `-ffp-contract=on`

Also, this option resets following options to their target-dependent defaults.

* `-f[no-]math-errno`

There is ambiguity about how `-ffp-contract`, `-ffast-math`,
and `-fno-fast-math` behave when combined. To keep the value of
`-ffp-contract` consistent, we define this set of rules:

* `-ffast-math` sets `ffp-contract` to `fast`.

* `-fno-fast-math` sets `-ffp-contract` to `on` (`fast` for CUDA and HIP).

* If `-ffast-math` and `-ffp-contract` are both seen, but `-ffast-math` is not
  followed by `-fno-fast-math`, `ffp-contract` will be given the value of
  whichever option was last seen.

* If `-fno-fast-math` is seen and `-ffp-contract` has been seen at least once,
  the `ffp-contract` will get the value of the last seen value of
  `-ffp-contract`.

* If `-fno-fast-math` is seen and `-ffp-contract` has not been seen, the
  `-ffp-contract` setting is determined by the default value of
  `-ffp-contract`.

Note: `-fno-fast-math` causes `crtfastmath.o` to not be linked with code
unless `-mdaz-ftz` is present.

**`-fdenormal-fp-math=<value>`**

Select which denormal numbers the code is permitted to require.

Valid values are:

* `ieee` - IEEE 754 denormal numbers
* `preserve-sign` - the sign of a flushed-to-zero number is preserved in the
  sign of 0
* `positive-zero` - denormals are flushed to positive zero

The default value depends on the target. For most targets, it defaults to
`ieee`.

**`-f[no-]strict-float-cast-overflow`**

When a floating-point value is not representable in a destination integer
type, the code has undefined behavior according to the language standard.
By default, Clang will not guarantee any particular result in that case.
With the 'no-strict' option, Clang will saturate towards the smallest and
largest representable integer values instead. NaNs will be converted to zero.
Defaults to `-fstrict-float-cast-overflow`.

**`-f[no-]math-errno`**

Require math functions to indicate errors by setting errno. The default varies
by ToolChain.  `-fno-math-errno` allows optimizations that might cause standard
C math functions to not set `errno`. For example, on some systems, the math
function `sqrt` is specified as setting `errno` to `EDOM` when the input is
negative. On these systems, the compiler cannot normally optimize a call to
`sqrt` to use inline code (e.g. the x86 `sqrtsd` instruction) without
additional checking to ensure that `errno` is set appropriately.
`-fno-math-errno` permits these transformations.

On some targets, math library functions never set `errno`, and so
`-fno-math-errno` is the default. This includes most BSD-derived systems,
including Darwin. :::

Control floating point exception behavior. `-fno-trapping-math` allows
optimizations that assume that floating point operations cannot generate traps
such as divide-by-zero, overflow and underflow.

- The option `-ftrapping-math` behaves identically to
  `-ffp-exception-behavior=strict`.
- The option `-fno-trapping-math` behaves identically to
  `-ffp-exception-behavior=ignore`.   This is the default. :::

Specify when the compiler is permitted to form fused floating-point
operations, such as fused multiply-add (FMA). Fused operations are
permitted to produce more precise results than performing the same
operations separately.

The C and C++ standards permit intermediate floating-point results within an
expression to be computed with more precision than their type would
normally allow. This permits operation fusing, and Clang takes advantage
of this by default (`on`). Fusion across statements is not compliant with
the C and C++ standards but can be enabled using `-ffp-contract=fast`.

Fusion can be controlled with the `FP_CONTRACT` and `clang fp contract`
pragmas. Please note that pragmas will be ignored with
`-ffp-contract=fast`, and refer to the pragma documentation for a
description of how the pragmas interact with the different `-ffp-contract`
option values.

Valid values are:

* `fast`: enable fusion across statements disregarding pragmas, breaking
  compliance with the C and C++ standards (default for CUDA).
* `on`: enable C and C++ standard compliant fusion in the same statement
  unless dictated by pragmas (default for languages other than CUDA/HIP)
* `off`: disable fusion
* `fast-honor-pragmas`: fuse across statements unless dictated by pragmas
  (default for HIP)

**`-f[no-]honor-infinities`**

Allow floating-point optimizations that assume arguments and results are
not +-Inf.
Defaults to `-fhonor-infinities`.

If both `-fno-honor-infinities` and `-fno-honor-nans` are used,
has the same effect as specifying `-ffinite-math-only`.

**`-f[no-]honor-nans`**

Allow floating-point optimizations that assume arguments and results are
not NaNs.
Defaults to `-fhonor-nans`.

If both `-fno-honor-infinities` and `-fno-honor-nans` are used,
has the same effect as specifying `-ffinite-math-only`.

**`-f[no-]approx-func`**

Allow certain math function calls (such as `log`, `sqrt`, `pow`, etc)
to be replaced with an approximately equivalent set of instructions
or alternative math function calls. For example, a `pow(x, 0.25)`
may be replaced with `sqrt(sqrt(x))`, despite being an inexact result
in cases where `x` is `-0.0` or `-inf`.
Defaults to `-fno-approx-func`.

**`-f[no-]signed-zeros`**

Allow optimizations that ignore the sign of floating point zeros.
Defaults to `-fsigned-zeros`.

**`-f[no-]associative-math`**

Allow floating point operations to be reassociated.
Defaults to `-fno-associative-math`.

**`-f[no-]reciprocal-math`**

Allow division operations to be transformed into multiplication by a
reciprocal. This can be significantly faster than an ordinary division
but can also have significantly less precision. Defaults to
`-fno-reciprocal-math`.

**`-f[no-]unsafe-math-optimizations`**

Allow unsafe floating-point optimizations.
`-funsafe-math-optimizations` also implies:

* `-fapprox-func`
* `-fassociative-math`
* `-freciprocal-math`
* `-fno-signed-zeros`
* `-fno-trapping-math`
* `-ffp-contract=fast`

`-fno-unsafe-math-optimizations` implies:

* `-fno-approx-func`
* `-fno-associative-math`
* `-fno-reciprocal-math`
* `-fsigned-zeros`
* `-ffp-contract=on`

There is ambiguity about how `-ffp-contract`,
`-funsafe-math-optimizations`, and `-fno-unsafe-math-optimizations`
behave when combined. Explanation in `-fno-fast-math` also applies
to these options.

Defaults to `-fno-unsafe-math-optimizations`.

**`-f[no-]finite-math-only`**

Allow floating-point optimizations that assume arguments and results are
not NaNs or +-Inf. `-ffinite-math-only` defines the
`__FINITE_MATH_ONLY__` preprocessor macro.
`-ffinite-math-only` implies:

* `-fno-honor-infinities`
* `-fno-honor-nans`

`-ffno-inite-math-only` implies:

* `-fhonor-infinities`
* `-fhonor-nans`

Defaults to `-fno-finite-math-only`.

**`-f[no-]rounding-math`**

Force floating-point operations to honor the dynamically-set rounding mode by
default.

The result of a floating-point operation often cannot be exactly represented in
the result type and therefore must be rounded.  IEEE 754 describes different
rounding modes that control how to perform this rounding, not all of which are
supported by all implementations.  C provides interfaces (`fesetround` and
`fesetenv`) for dynamically controlling the rounding mode, and while it also
recommends certain conventions for changing the rounding mode, these
conventions are not typically enforced in the ABI.  Since the rounding mode
changes the numerical result of operations, the compiler must understand
something about it in order to optimize floating point operations.

Note that floating-point operations performed as part of constant
initialization are formally performed prior to the start of the program and are
therefore not subject to the current rounding mode.  This includes the
initialization of global variables and local `static` variables.
Floating-point operations in these contexts will be rounded using
`FE_TONEAREST`.

- The option `-fno-rounding-math` allows the compiler to assume that the
  rounding mode is set to `FE_TONEAREST`.  This is the default.
- The option `-frounding-math` forces the compiler to honor the dynamically-set
  rounding mode.  This prevents optimizations which might affect results if the
  rounding mode changes or is different from the default; for example, it
  prevents floating-point operations from being reordered across most calls and
  prevents constant-folding when the result is not exactly representable. :::

Specify floating point behavior. `-ffp-model` is an umbrella option that
encompasses functionality provided by other, single purpose, floating point
options.  Valid values are: `precise`, `strict`, `fast`, and `aggressive`.
Details:

* `precise` Disables optimizations that are not value-safe on
  floating-point data, although FP contraction (FMA) is enabled
  (`-ffp-contract=on`). This is the default behavior. This value resets
  `-fmath-errno` to its target-dependent default.
* `strict` Enables `-frounding-math` and
  `-ffp-exception-behavior=strict`, and disables contractions (FMA).  All
  of the `-ffast-math` enablements are disabled. Enables
  `STDC FENV_ACCESS`: by default `FENV_ACCESS` is disabled. This option
  setting behaves as though `#pragma STDC FENV_ACCESS ON` appeared at the
  top of the source file.
* `fast` Behaves identically to specifying `-funsafe-math-optimizations`,
  `-fno-math-errno` and `-fcomplex-arithmetic=promoted`
  `ffp-contract=fast`
* `aggressive` Behaves identically to specifying both `-ffast-math` and
  `ffp-contract=fast`

Note: If your command line specifies multiple instances of the `-ffp-model`
option, or if your command line option specifies `-ffp-model` and later on the
command line selects a floating point option that has the effect of negating
part of the  `ffp-model` that has been selected, then the compiler will issue a
diagnostic warning that the override has occurred. :::

Specify the floating-point exception behavior.

Valid values are: `ignore`, `maytrap`, and `strict`.
The default value is `ignore`.  Details:

* `ignore` The compiler assumes that the exception status flags will not be read and that floating point exceptions will be masked.
* `maytrap` The compiler avoids transformations that may raise exceptions that would not have been raised by the original code. Constant folding performed by the compiler is exempt from this option.
* `strict` The compiler ensures that all transformations strictly preserve the floating point exception semantics of the original code.

**`-ffp-eval-method=<value>`**

Specify the floating-point evaluation method for intermediate results within
a single expression of the code.

Valid values are: `source`, `double`, and `extended`.
For 64-bit targets, the default value is `source`. For 32-bit x86 targets,
however, in the case of NETBSD 6.99.26 and under, the default value is
`double`; in the case of NETBSD greater than 6.99.26, with NoSSE, the
default value is `extended`, with SSE the default value is `source`.
Details:

* `source` The compiler uses the floating-point type declared in the source
  program as the evaluation method.
* `double` The compiler uses `double` as the floating-point evaluation method
  for all float expressions of type that is narrower than `double`.
* `extended` The compiler uses `long double` as the floating-point evaluation
  method for all float expressions of type that is narrower than `long double`.

**`-f[no-]protect-parens`**

This option pertains to floating-point types, complex types with floating-point
components, and vectors of these types. Some arithmetic expression
transformations that are mathematically correct and permissible according to
the C and C++ language standards may be incorrect when dealing with
floating-point types, such as reassociation and distribution. Further, the
optimizer may ignore parentheses when computing arithmetic expressions in
circumstances where the parenthesized and unparenthesized expression express
the same mathematical value. For example (a+b)+c is the same mathematical value
as a+(b+c), but the optimizer is free to evaluate the additions in any order
regardless of the parentheses. When enabled, this option forces the optimizer
to honor the order of operations with respect to parentheses in all
circumstances. Defaults to `-fno-protect-parens`.

Note that floating-point contraction (option `-ffp-contract=`) is disabled
when `-fprotect-parens` is enabled.  Also note that in safe floating-point
modes, such as `-ffp-model=precise` or `-ffp-model=strict`, this option
has no effect because the optimizer is prohibited from making unsafe
transformations.

**`-fexcess-precision:`**

The C and C++ standards allow floating-point expressions to be computed as if
intermediate results had more precision (and/or a wider range) than the type
of the expression strictly allows.  This is called excess precision
arithmetic.
Excess precision arithmetic can improve the accuracy of results (although not
always), and it can make computation significantly faster if the target lacks
direct hardware support for arithmetic in a particular type.  However, it can
also undermine strict floating-point reproducibility.

Under the standards, assignments and explicit casts force the operand to be
converted to its formal type, discarding any excess precision.  Because data
can only flow between statements via an assignment, this means that the use
of excess precision arithmetic is a reliable local property of a single
statement, and results do not change based on optimization.  However, when
excess precision arithmetic is in use, Clang does not guarantee strict
reproducibility, and future compiler releases may recognize more
opportunities to use excess precision arithmetic, e.g. with floating-point
builtins.

Clang does not use excess precision arithmetic for most types or on most
targets. For example, even on pre-SSE X86 targets where `float` and
`double` computations must be performed in the 80-bit X87 format, Clang
rounds all intermediate results correctly for their type.  Clang currently
uses excess precision arithmetic by default only for the following types and
targets:

* `_Float16` on X86 targets without `AVX512-FP16`.

The `-fexcess-precision=<value>` option can be used to control the use of
excess precision arithmetic.  Valid values are:

* `standard` - The default.  Allow the use of excess precision arithmetic
  under the constraints of the C and C++ standards. Has no effect except on
  the types and targets listed above.
* `fast` - Accepted for GCC compatibility, but currently treated as an
  alias for `standard`.
* `16` - Forces `_Float16` operations to be emitted without using excess
  precision arithmetic.

**`-fcomplex-arithmetic=<value>:`**

This option specifies the implementation for complex multiplication and division.

Valid values are: `basic`, `improved`, `full` and `promoted`.

* `basic` Implementation of complex division and multiplication using
  algebraic formulas at source precision. No special handling to avoid
  overflow. NaN and infinite values are not handled.
* `improved` Implementation of complex division using the Smith algorithm
  at source precision. Smith's algorithm for complex division.
  See SMITH, R. L. Algorithm 116: Complex division. Commun. ACM 5, 8 (1962).
  This value offers improved handling for overflow in intermediate
  calculations, but overflow may occur. NaN and infinite values are not
  handled in some cases.
* `full` Implementation of complex division and multiplication using a
  call to runtime library functions (generally the case, but the BE might
  sometimes replace the library call if it knows enough about the potential
  range of the inputs). Overflow and non-finite values are handled by the
  library implementation. For the case of multiplication, overflow will occur in
  accordance with normal floating-point rules. This is the default value.
* `promoted` Implementation of complex division using algebraic formulas at
  higher precision. Overflow is handled. Non-finite values are handled in some
  cases. If the target does not have native support for a higher-precision
  data type, the implementation for the complex operation using the Smith
  algorithm will be used. Overflow may still occur in some cases. NaN and
  infinite values are not handled.

**`-fcx-limited-range:`**

This option is aliased to `-fcomplex-arithmetic=basic`. It enables the
naive mathematical formulas for complex division and multiplication with no
NaN checking of results. The default is `-fno-cx-limited-range` aliased to
`-fcomplex-arithmetic=full`. This option is enabled by the `-ffast-math`
option.

**`-fcx-fortran-rules:`**

This option is aliased to `-fcomplex-arithmetic=improved`. It enables the
naive mathematical formulas for complex multiplication and enables application
of Smith's algorithm for complex division. See SMITH, R. L. Algorithm 116:
Complex division. Commun. ACM 5, 8 (1962).
The default is `-fno-cx-fortran-rules` aliased to
`-fcomplex-arithmetic=full`.

#### Accessing the floating point environment

Many targets allow floating point operations to be configured to control things
such as how inexact results should be rounded and how exceptional conditions
should be handled. This configuration is called the floating point environment.
C and C++ restrict access to the floating point environment by default, and the
compiler is allowed to assume that all operations are performed in the default
environment. When code is compiled in this default mode, operations that depend
on the environment (such as floating-point arithmetic and `FLT_ROUNDS`) may have
undefined behavior if the dynamic environment is not the default environment; for
example, `FLT_ROUNDS` may or may not simply return its default value for the target
instead of reading the dynamic environment, and floating-point operations may be
optimized as if the dynamic environment were the default. Similarly, it is undefined
behavior to change the floating point environment in this default mode, for example
by calling the `fesetround` function.
C provides two pragmas to allow code to dynamically modify the floating point environment:

- `#pragma STDC FENV_ACCESS ON` allows dynamic changes to the entire floating
  point environment.
- `#pragma STDC FENV_ROUND FE_DYNAMIC` allows dynamic changes to just the floating
  point rounding mode. This may be more optimizable than `FENV_ACCESS ON` because
  the compiler can still ignore the possibility of floating-point exceptions by default.

Both of these can be used either at the start of a block scope, in which case
they cover all code in that scope (unless they're turned off in a child scope),
or at the top level in a file, in which case they cover all subsequent function
bodies until they're turned off. Note that it is undefined behavior to enter
code that is *not* covered by one of these pragmas from code that *is* covered
by one of these pragmas unless the floating point environment has been restored
to its default state. See the C standard for more information about these pragmas.

The command line option `-frounding-math` behaves as if the translation unit
began with `#pragma STDC FENV_ROUND FE_DYNAMIC`. The command line option
`-ffp-model=strict` behaves as if the translation unit began with `#pragma STDC FENV_ACCESS ON`.

Code that just wants to use a specific rounding mode for specific floating point
operations can avoid most of the hazards of the dynamic floating point environment
by using `#pragma STDC FENV_ROUND` with a value other than `FE_DYNAMIC`.

#### A note about `crtfastmath.o`

`-ffast-math` and `-funsafe-math-optimizations` without the `-shared`
option cause `crtfastmath.o` to be
automatically linked, which adds a static constructor that sets the FTZ/DAZ
bits in MXCSR, affecting not only the current compilation unit but all static
and shared libraries included in the program. This decision can be overridden
by using either the flag `-mdaz-ftz` or `-mno-daz-ftz` to respectively
link or not link `crtfastmath.o`.

#### A note about `__FLT_EVAL_METHOD__`

The `__FLT_EVAL_METHOD__` is not defined as a traditional macro, and so it
will not appear when dumping preprocessor macros. Instead, the value
`__FLT_EVAL_METHOD__` expands to is determined at the point of expansion
either from the value set by the `-ffp-eval-method` command line option or
from the target. This is because the `__FLT_EVAL_METHOD__` macro
cannot expand to the correct evaluation method in the presence of a `#pragma`
which alters the evaluation method. An error is issued if
`__FLT_EVAL_METHOD__` is expanded inside a scope modified by
`#pragma clang fp eval_method`.

#### A note about Floating Point Constant Evaluation

In C, the only place floating point operations are guaranteed to be evaluated
during translation is in the initializers of variables of static storage
duration, which are all notionally initialized before the program begins
executing (and thus before a non-default floating point environment can be
entered). But C++ has many more contexts where floating point constant
evaluation occurs. Specifically: for static/thread-local variables,
first try evaluating the initializer in a constant context, including in the
constant floating point environment (just like in C), and then, if that fails,
fall back to emitting runtime code to perform the initialization (which might
in general be in a different floating point environment).

Consider this example when compiled with `-frounding-math`

```console
constexpr float func_01(float x, float y) {
  return x + y;
}
float V1 = func_01(1.0F, 0x0.000001p0F);
```

The C++ rule is that initializers for static storage duration variables are
first evaluated during translation (therefore, in the default rounding mode),
and only evaluated at runtime (and therefore in the runtime rounding mode) if
the compile-time evaluation fails. This is in line with the C rules;
C11 F.8.5 says: *All computation for automatic initialization is done (as if)
at execution time; thus, it is affected by any operative modes and raises
floating-point exceptions as required by IEC 60559 (provided the state for the
FENV_ACCESS pragma is ‘‘on’’). All computation for initialization of objects
that have static or thread storage duration is done (as if) at translation
time.* C++ generalizes this by adding another phase of initialization
(at runtime) if the translation-time initialization fails, but the
translation-time evaluation of the initializer of succeeds, it will be
treated as a constant initializer.

### Controlling Code Generation

Clang provides a number of ways to control code generation. The options
are listed below.

**`-f[no-]sanitize=check1,check2,...`**

Turn on runtime checks or mitigations for various forms of undefined or
suspicious behavior. These are disabled by default.

The following options enable runtime checks for various forms of undefined
or suspicious behavior:

- (opt_fsanitize_address)=
  `-fsanitize=address`:
  `AddressSanitizer`, a memory error
  detector.
- (opt_fsanitize_thread)=
  `-fsanitize=thread`: `ThreadSanitizer`, a data race detector.
- (opt_fsanitize_memory)=
  `-fsanitize=memory`: `MemorySanitizer`,
  a detector of uninitialized reads. Requires instrumentation of all
  program code.
- (opt_fsanitize_undefined)=
  `-fsanitize=undefined`: `UndefinedBehaviorSanitizer`,
  a fast and compatible undefined behavior checker.
- (opt_fsanitize_type)=
  `-fsanitize=type`: `TypeSanitizer`, a detector for strict
  aliasing violations.
-  `-fsanitize=dataflow`: `DataFlowSanitizer`, a general data
   flow analysis.
-  `-fsanitize=cfi`: `control flow integrity`
   checks. Requires `-flto`.
-  `-fsanitize=kcfi`: kernel indirect call forward-edge control flow
   integrity.
-  `-fsanitize=safe-stack`: `safe stack`
   protection against stack-based memory corruption errors.
-  `-fsanitize=realtime`: `RealtimeSanitizer`,
   a real-time safety checker.

The following options enable runtime mitigations for various forms of
undefined or suspicious behavior:

-  `-fsanitize=alloc-token`: Enables `allocation tokens`
   for allocator-level heap organization strategies, such as for security
   hardening. It passes type-derived token IDs to a compatible memory
   allocator. Requires linking against a token-aware allocator.

There are more fine-grained checks available: see
the `list` of specific kinds of
undefined behavior that can be detected and the `list`
of control flow integrity schemes.

The `-fsanitize=` argument must also be provided when linking, in
order to link to the appropriate runtime library.

It is not possible to combine more than one of the `-fsanitize=address`,
`-fsanitize=thread`, and `-fsanitize=memory` checkers in the same
program.

**`-f[no-]sanitize-recover=check1,check2,...`**

**`-f[no-]sanitize-recover[=all]`**

Controls which checks enabled by `-fsanitize=` flag are non-fatal.
If the check is fatal, program will halt after the first error
of this kind is detected and error report is printed.

By default, non-fatal checks are those enabled by
`UndefinedBehaviorSanitizer`,
except for `-fsanitize=return` and `-fsanitize=unreachable`. Some
sanitizers may not support recovery (or not support it by default
e.g. `AddressSanitizer`), and always crash the program after the issue
is detected.

Note that the `-fsanitize-trap` flag has precedence over this flag.
This means that if a check has been configured to trap elsewhere on the
command line, or if the check traps by default, this flag will not have
any effect unless that sanitizer's trapping behavior is disabled with
`-fno-sanitize-trap`.

For example, if a command line contains the flags
`-fsanitize=undefined -fsanitize-trap=undefined`, the flag
`-fsanitize-recover=alignment`
will have no effect on its own; it will need to be accompanied by
`-fno-sanitize-trap=alignment`.

**`-f[no-]sanitize-trap=check1,check2,...`**

**`-f[no-]sanitize-trap[=all]`**

Controls which checks enabled by the `-fsanitize=` flag trap. This
option is intended for use in cases where the sanitizer runtime cannot
be used (for instance, when building libc or a kernel module), or where
the binary size increase caused by the sanitizer runtime is a concern.

This flag is only compatible with `control flow integrity` schemes and `UndefinedBehaviorSanitizer`
checks other than `vptr`.

This flag is enabled by default for sanitizers in the `cfi` group.

**`-fsanitize-ignorelist=/path/to/ignorelist/file`**

Disable or modify sanitizer checks for objects (source files, functions,
variables, types) listed in the file. See
`SanitizerSpecialCaseList` for file format description.

**`-fno-sanitize-ignorelist`**

Don't use ignorelist file, if it was specified earlier in the command line.

**`-f[no-]sanitize-coverage=[type,features,...]`**

Enable simple code coverage in addition to certain sanitizers.
See `SanitizerCoverage` for more details.

**`-f[no-]sanitize-address-outline-instrumentation`**

Controls how address sanitizer code is generated. If enabled will always use
a function call instead of inlining the code. Turning this option on could
reduce the binary size, but might result in a worse run-time performance.

See `AddressSanitizer` for more details.

**`-f[no-]sanitize-type-outline-instrumentation`**

Controls how type sanitizer code is generated. If enabled will always use
a function call instead of inlining the code. Turning this option off may
result in better run-time performance, but will increase binary size and
compilation overhead.

See `TypeSanitizer` for more details.

**`-f[no-]sanitize-stats`**

Enable simple statistics gathering for the enabled sanitizers.
See `SanitizerStats` for more details.

**`-fsanitize-undefined-trap-on-error`**

Deprecated alias for `-fsanitize-trap=undefined`.

**`-fsanitize-cfi-cross-dso`**

Enable cross-DSO control flow integrity checks. This flag modifies
the behavior of sanitizers in the `cfi` group to allow checking
of cross-DSO virtual and indirect calls.

**`-fsanitize-cfi-icall-generalize-pointers`**

Generalize pointers in return and argument types in function type signatures
checked by Control Flow Integrity indirect call checking. See
`ControlFlowIntegrity` for more details.

**`-fsanitize-cfi-icall-experimental-normalize-integers`**

Normalize integers in return and argument types in function type signatures
checked by Control Flow Integrity indirect call checking. See
`ControlFlowIntegrity` for more details.

This option is currently experimental.

**`-fsanitize-kcfi-arity`**

Extends kernel indirect call forward-edge control flow integrity with
additional function arity information (for supported targets). See
`ControlFlowIntegrity` for more details.

**`-fsanitize-trap-loop`**

When a UBSan or CFI check fails in trapping mode, spin in an infinite
loop instead of executing a trap instruction. Conditional branching
in an infinite loop has been experimentally determined to be executed
more efficiently (when the branch is not taken) than a conditional
branch to a trap instruction on AMD and older Intel microarchitectures,
and is also more code size efficient by avoiding the need to emit a
trap instruction and possibly a long branch instruction.

This behavior may be used as-is, but it is also designed to be
used in combination with an interrupt handler that detects that the
program is stuck in such an infinite loop and terminates the program,
effectively emulating the behavior without this option. To facilitate
this, the following guarantees about the infinite loop generated by
this option are provided:

- On i386 and x86_64, the loop is guaranteed to consist of a single
  short conditional branch instruction that branches to
  itself. Specifically, the first byte of the instruction will be
  between 0x70 and 0x7F, and the second byte will be 0xFE.

- There are currently no guarantees about instructions used by other
  targets.

**`-fstrict-bool`**

 `bool` values are stored to memory as 8-bit values on most targets. C and
 C++ specify that it is undefined behavior to put a value other than 0 or 1
 in the storage of a `bool` value, and with `-fstrict-bool`, Clang
 leverages this knowledge for optimization opportunities. When this
 assumption is violated, for instance if invalid data is `memcpy`ed over a
 `bool`, the optimized code can lead to memory corruption.
 `-fstrict-bool` is enabled by default.

**`-fno-strict-bool[={truncate|nonzero}]`**

 Disable optimizations based on the assumption that all `bool` values,
 which are typically represented as 8-bit integers in memory, only ever
 contain bit patterns 0 or 1. When `=truncate` is specified, a `bool`
 is true if its least significant bit is set, and false otherwise. When
 `=nonzero` is specified, a `bool` is true when any bit is set, and
 false otherwise. The default is `=nonzero`.

 `-fno-strict-bool` does not permit developers to store a value other
 than 0 or 1 in a `bool`: it is a safety net against mistakes, such as
 `memcpy`ing invalid data over a `bool`. Using invalid `bool` bit
 patterns is still undefined behavior, even as this option limits the
 negative consequences. In particular, enabling the UBSan
 `-fsanitize=bool` check will continue to trap for invalid `bool`
 values when `-fno-strict-bool` is also specified, and program parts
 that were compiled without `-fno-strict-bool` (or by different
 compilers that have no equivalent option) will continue to behave
 erratically.

**`-fstrict-vtable-pointers`**

Enable optimizations based on the strict rules for overwriting polymorphic
C++ objects, i.e. the vptr is invariant during an object's lifetime.
This enables better devirtualization. Turned off by default, because it is
still experimental.

**`-fwhole-program-vtables`**

Enable whole-program vtable optimizations, such as single-implementation
devirtualization and virtual constant propagation, for classes with
`hidden LTO visibility`. Requires `-flto`.

**`-f[no-]split-lto-unit`**

Controls splitting the `LTO unit` into regular LTO and
`ThinLTO` portions, when compiling with -flto=thin. Defaults to false
unless `-fsanitize=cfi` or `-fwhole-program-vtables` are specified, in
which case it defaults to true. Splitting is required with `fsanitize=cfi`,
and it is an error to disable via `-fno-split-lto-unit`. Splitting is
optional with `-fwhole-program-vtables`, however, it enables more
aggressive whole program vtable optimizations (specifically virtual constant
propagation).

When enabled, vtable definitions and select virtual functions are placed
in the split regular LTO module, enabling more aggressive whole program
vtable optimizations required for CFI and virtual constant propagation.
However, this can increase the LTO link time and memory requirements over
pure ThinLTO, as all split regular LTO modules are merged and LTO linked
with regular LTO.

**`-fdevirtualize-speculatively`**

Enable speculative devirtualization optimization where a virtual call
can be transformed into a direct call under the assumption that its
object is of a particular type. A runtime check is inserted to validate
the assumption before making the direct call, and if the check fails,
the original virtual call is made instead. This optimization can enable
more inlining opportunities and better optimization of the direct call.
This is different from whole program devirtualization optimization
that rely on global analysis and hidden visibility of the objects to prove
that the object is always of a particular type at a virtual call site.
This optimization doesn't require global analysis or hidden visibility.
This optimization doesn't devirtualize all virtual calls, but only
when there's a single implementation of the virtual function in the module.
There could be a single implementation of the virtual function
either because the function is not overridden in any derived class,
or because all objects are instances of the same class/type.

Ex of IR before the optimization:

```llvm
%vtable = load ptr, ptr %BV, align 8, !tbaa !6
%0 = tail call i1 @llvm.public.type.test(ptr %vtable, metadata !"_ZTS4Base")
tail call void @llvm.assume(i1 %0)
%0 = load ptr, ptr %vtable, align 8
tail call void %0(ptr noundef nonnull align 8 dereferenceable(8) %BV)
ret void
```

IR after the optimization:

```llvm
%vtable = load ptr, ptr %BV, align 8, !tbaa !12
%0 = load ptr, ptr %vtable, align 8
%1 = icmp eq ptr %0, @_ZN4Base17virtual_function1Ev
br i1 %1, label %if.true.direct_targ, label %if.false.orig_indirect, !prof !15
if.true.direct_targ:                              ; preds = %entry
  tail call void @_ZN4Base17virtual_function1Ev(ptr noundef nonnull align 8 dereferenceable(8) %BV)
  br label %if.end.icp
if.false.orig_indirect:                           ; preds = %entry
  tail call void %0(ptr noundef nonnull align 8 dereferenceable(8) %BV)
  br label %if.end.icp
if.end.icp:                                       ; preds = %if.false.orig_indirect, %if.true.direct_targ
  ret void
```

This feature is turned off by default.

**`-f[no-]unique-source-file-names`**

When enabled, allows the compiler to assume that each object file
passed to the linker has a unique identifier. The identifier for
an object file is either the source file path or the value of the
argument `-funique-source-file-identifier` if specified. This is
useful for reducing link times when doing ThinLTO in combination with
whole-program devirtualization or CFI.

The full source path or identifier passed to the compiler must be
unique. This means that, for example, the following is a usage error:

```console
$ cd foo
$ clang -funique-source-file-names -c foo.c
$ cd ../bar
$ clang -funique-source-file-names -c foo.c
$ cd ..
$ clang foo/foo.o bar/foo.o
```

but this is not:

```console
$ clang -funique-source-file-names -c foo/foo.c
$ clang -funique-source-file-names -c bar/foo.c
$ clang foo/foo.o bar/foo.o
```

A misuse of this flag may result in a duplicate symbol error at
link time.

**`-funique-source-file-identifier=IDENTIFIER`**

Used with `-funique-source-file-names` to specify a source file
identifier.

**`-fforce-emit-vtables`**

In order to improve devirtualization, forces emitting of vtables even in
modules where it isn't necessary. It causes more inline virtual functions
to be emitted.

**`-fno-assume-sane-operator-new`**

Don't assume that the C++'s new operator is sane.

This option tells the compiler to do not assume that C++'s global
new operator will always return a pointer that does not alias any
other pointer when the function returns.

**`-fassume-nothrow-exception-dtor`**

Assume that an exception object' destructor will not throw, and generate
less code for catch handlers. A throw expression of a type with a
potentially-throwing destructor will lead to an error.

By default, Clang assumes that the exception object may have a throwing
destructor. For the Itanium C++ ABI, Clang generates a landing pad to
destroy local variables and call `_Unwind_Resume` for the code
`catch (...) { ... }`. This option tells Clang that an exception object's
destructor will not throw and code simplification is possible.

**`-ftrap-function=[name]`**

Instruct code generator to emit a function call to the specified
function name for `__builtin_trap()`.

LLVM code generator translates `__builtin_trap()` to a trap
instruction if it is supported by the target ISA. Otherwise, the
builtin is translated into a call to `abort`. If this option is
set, then the code generator will always lower the builtin to a call
to the specified function regardless of whether the target ISA has a
trap instruction. This option is useful for environments (e.g.
deeply embedded) where a trap cannot be properly handled, or when
some custom behavior is desired.

**`-ftls-model=[model]`**

Select which TLS model to use.

Valid values are: `global-dynamic`, `local-dynamic`,
`initial-exec` and `local-exec`. The default value is
`global-dynamic`. The compiler may use a different model if the
selected model is not supported by the target, or if a more
efficient model can be used. The TLS model can be overridden per
variable using the `tls_model` attribute.

**`-femulated-tls`**

Select emulated TLS model, which overrides all -ftls-model choices.

In emulated TLS mode, all access to TLS variables are converted to
calls to __emutls_get_address in the runtime library.

**`-mhwdiv=[values]`**

Select the ARM modes (arm or thumb) that support hardware division
instructions.

Valid values are: `arm`, `thumb` and `arm,thumb`.
This option is used to indicate which mode (arm or thumb) supports
hardware division instructions. This only applies to the ARM
architecture.

**`-m[no-]crc`**

Enable or disable CRC instructions.

This option is used to indicate whether CRC instructions are to
be generated. This only applies to the ARM architecture.

CRC instructions are enabled by default on ARMv8.

**`-mgeneral-regs-only`**

Generate code which only uses the general purpose registers.

This option restricts the generated code to use general registers
only. This only applies to the AArch64 architecture.

**`-mbranch-protection=features`**

Select the branch protection features to use for ARM and AArch64 targets.
`features` can be `none`, `standard`, or a `+`-separated list of
`bti`, `gcs`, and `pac-ret` with optional `pac-ret` modifiers.

`none` is the default and turns off all types of branch protection.

`standard` turns on all branch protection features that are valid for the
target platform. If a feature has additional tuning options, `standard`
sets them to their standard level.

`pac-ret` turns on return address signing to its standard level: signing
functions that save the return address to memory (non-leaf functions
practically always do this) using the A-key. On AArch64 Windows targets,
`pac-ret` uses the B-key by default.

`+leaf` extends the `pac-ret` signing to include leaf functions.

`+b-key` can be used to sign functions with the B-key instead of the A-key
on AArch64. `b-key` is accepted but ignored for ARM targets.

`+pc` enables the PAuth-LR form of return address signing.

`bti` turns on the Branch Target Identification mechanism.

`gcs` turns on Guarded Control Stack compatible code generation.

**`-mcompact-branches=[values]`**

Control the usage of compact branches for MIPSR6.

Valid values are: `never`, `optimal` and `always`.
The default value is `optimal` which generates compact branches
when a delay slot cannot be filled. `never` disables the usage of
compact branches and `always` generates compact branches whenever
possible.

**`-f[no-]max-type-align=[number]`**

Instruct the code generator to not enforce a higher alignment than the given
number (of bytes) when accessing memory via an opaque pointer or reference.
This cap is ignored when directly accessing a variable or when the pointee
type has an explicit “aligned” attribute.

The value should usually be determined by the properties of the system allocator.
Some builtin types, especially vector types, have very high natural alignments;
when working with values of those types, Clang usually wants to use instructions
that take advantage of that alignment.  However, many system allocators do
not promise to return memory that is more than 8-byte or 16-byte-aligned.  Use
this option to limit the alignment that the compiler can assume for an arbitrary
pointer, which may point onto the heap.

This option does not affect the ABI alignment of types; the layout of structs and
unions and the value returned by the alignof operator remain the same.

This option can be overridden on a case-by-case basis by putting an explicit
“aligned” alignment on a struct, union, or typedef.  For example:

```c++
#include <immintrin.h>
// Make an aligned typedef of the AVX-512 16-int vector type.
typedef __v16si __aligned_v16si __attribute__((aligned(64)));

void initialize_vector(__aligned_v16si *v) {
  // The compiler may assume that ‘v’ is 64-byte aligned, regardless of the
  // value of -fmax-type-align.
}
```

**`-faddrsig, -fno-addrsig`**

Controls whether Clang emits an address-significance table into the object
file. Address-significance tables allow linkers to implement
[safe ICF](https://research.google.com/pubs/archive/36912.pdf) without the false
positives that can result from other implementation techniques such as
relocation scanning. Address-significance tables are enabled by default
on ELF targets when using the integrated assembler.

**`-f[no-]unique-internal-linkage-names`**

Controls whether Clang emits a unique (best-effort) symbol name for internal
linkage symbols.  When this option is set, compiler hashes the main source
file path from the command line and appends it to all internal symbols. If a
program contains multiple objects compiled with the same command-line source
file path, the symbols are not guaranteed to be unique.  This option is
particularly useful in attributing profile information to the correct
function when multiple functions with the same private linkage name exist
in the binary.

It should be noted that this option cannot guarantee uniqueness and the
following is an example where it is not unique when two modules contain
symbols with the same private linkage name:

```console
$ cd $P/foo && clang -c -funique-internal-linkage-names name_conflict.c
$ cd $P/bar && clang -c -funique-internal-linkage-names name_conflict.c
$ cd $P && clang foo/name_conflict.o && bar/name_conflict.o
```

**`-f[no-]keep-inline-functions`**

Force inline functions to be emitted into the object file, even when they
have been inlined into all callers or are otherwise unused.

Except as noted below, the option keeps definitions of inline functions that
are available in the current translation unit. LTO observes the kept
definitions as being marked as used.

In C, functions declared with inline are kept, except where they are
C99 inline definitions or GNU C89/C90 extern inline functions. This
includes __attribute__((gnu_inline)) extern inline functions.

In C++, the option applies to functions declared inline (explicitly
or implicitly via constexpr or an in-class member-function definition),
including template specializations whose definitions are generated in this
translation unit. Inline functions with the gnu_inline attribute and
specializations subject to C++ explicit instantiation declarations
(extern template) are not kept. C++20 immediate functions (e.g., consteval)
are never emitted.

With C++20 named modules, the option applies to inline functions defined
in the current module unit, including functions that are not exported.
Imported definitions are affected when their definition is available in the
current translation unit.

-fno-keep-inline-functions (the default) restores normal inlining
behaviour.

**`-f[no-]basic-block-address-map:`**

Emits a `SHT_LLVM_BB_ADDR_MAP` section which includes address offsets for each
basic block in the program, relative to the parent function address.

**`-fbasic-block-sections=[all, list=<arg>, none]`**

Controls how Clang emits text sections for basic blocks. With values `all`
and `list=<arg>`, each basic block or a subset of basic blocks can be placed
in its own unique section.

With the `list=<arg>` option, a file containing the subset of basic blocks
that need to placed in unique sections can be specified.  The format of the
file is as follows.  For example, `list=spec.txt` where `spec.txt` is the
following:

```text
!foo
!!2
!_Z3barv
```

will place the machine basic block with `id 2` in function `foo` in a
unique section.  It will also place all basic blocks of functions `bar`
in unique sections.

Further, section clusters can also be specified using the `list=<arg>`
option.  For example, `list=spec.txt` where `spec.txt` contains:

```text
!foo
!!1 !!3 !!5
!!2 !!4 !!6
```

will create two unique sections for function `foo` with the first
containing the odd numbered basic blocks and the second containing the
even numbered basic blocks.

Basic block sections allow the linker to reorder basic blocks and enables
link-time optimizations like whole program inter-procedural basic block
reordering.

**`-fcodegen-data-generate[=<path>]`**

Emit the raw codegen (CG) data into custom sections in the object file.
Currently, this option also combines the raw CG data from the object files
into an indexed CG data file specified by the `<path>`, for LLD MachO only.
When the `<path>` is not specified, `default.cgdata` is created.
The CG data file combines all the outlining instances that occurred locally
in each object file.

```console
$ clang -fuse-ld=lld -Oz -fcodegen-data-generate code.cc
```

For linkers that do not yet support this feature, `llvm-cgdata` can be used
manually to merge this CG data in object files.

```console
$ clang -c -fuse-ld=lld -Oz -fcodegen-data-generate code.cc
$ llvm-cgdata --merge -o default.cgdata code.o
```

**`-fcodegen-data-use[=<path>]`**

Read the codegen data from the specified path to more effectively outline
functions across compilation units. When the `<path>` is not specified,
`default.cgdata` is used. This option can create many identically outlined
functions that can be optimized by the conventional linker’s identical code
folding (ICF).

```console
$ clang -fuse-ld=lld -Oz -Wl,--icf=safe -fcodegen-data-use code.cc
```

**`-falign-functions=<value>`**

Use at least the specified value as the alignment for emitted
functions. This value must be a power of 2. The compiler may further
increase the alignment of a specific function, or of all functions,
if required by the target or the ABI.

This option is overridden by the `aligned` function attribute. If
this option is specified, `-fpreferred-function-alignment`
is ignored.

**`-fpreferred-function-alignment=<value>`**

Use the specified value as the preferred alignment for emitted
functions. This value must be a power of 2. If this option is not
specified, the preferred alignment is determined in a target-specific
way.

The preferred alignment, if provided, is treated as a hint; the
final alignment of the function will generally be set to a value
somewhere between the target-determined minimum alignment and the
preferred alignment.

If `-falign-functions` is specified, or if the function has an
`aligned` attribute, this option is ignored.

**`-fdefined-pointer-subtraction`**

The C and C++ standards require both operands of a pointer subtraction to
refer to elements of the same array object. Clang normally exploits this
rule when lowering pointer subtraction operations, for example by emitting
IR constructs such as `sdiv exact` that rely on the computed byte offset
being an exact multiple of the pointee size.

`-fdefined-pointer-subtraction` disables these assumptions and emits IR
that preserves the behavior of pointer subtraction even when the standard
requirements are violated. This is primarily intended for low-level code,
such as kernels and boot loaders, that performs pointer arithmetic over
externally defined memory layouts rather than ordinary C or C++ objects.

**`-ftrivial-auto-var-init=[uninitialized, zero, pattern]`**

Initialize automatic variables that would otherwise be left uninitialized.
`zero` stores zeroes and `pattern` stores a repeated, target-specific byte
pattern chosen to be likely to fault or to look obviously wrong if it is ever
used as a pointer or a length. The default, `uninitialized`, disables the
feature.

This is a hardening measure, not a correctness feature: reading an
uninitialized variable remains undefined behavior, and the flag only bounds the
damage by making the value deterministic. Use `-Wuninitialized`, or a tool like
`MemorySanitizer`, to find such reads in the first place.

Individual variables can opt out with `__attribute__((uninitialized))`, and
whole functions with `__attribute__((no_trivial_auto_var_init))`.
`-ftrivial-auto-var-init-max-size=` skips variables above a given size, and
`-ftrivial-auto-var-init-stop-after=` stops after a given number of variables;
both exist to bound code size while triaging.

The initialization is normally emitted where the variable is declared. A `goto`
or a `switch` can jump over a declaration, in which case that point is never
reached:

```c
switch (c) {
  int x;         // jumped over by every case label
case 1:
  use(&x);       // x would be uninitialized without special handling
}
```

Clang emits the initialization at each jump that bypasses the declaration,
since such a jump re-enters the variable's scope. A variable bypassed inside a
loop is therefore re-initialized on every iteration, and a jump whose source and
destination are both inside the variable's scope does not re-initialize it,
because that jump never ends the variable's lifetime.

In a function containing a computed `goto` (`goto *ptr`), the jumps that bypass
a given declaration cannot be identified, so every variable in the function is
instead initialized once, in the function's entry block.

Note that in C this deliberately does not implement C 6.2.4p6, under which an
object's lifetime begins at entry into the block containing its declaration
rather than at the declaration itself. Modelling that would mean initializing
at block entry, which is more expensive and no more useful for the jumps this
feature exists to guard against. Clang applies the C++ rule in both languages.

### Strict Aliasing

The C and C++ standards require accesses to objects in memory to use l-values of
an appropriate type for the object. This is called *strict aliasing* or
*type-based alias analysis*. Strict aliasing enhances a variety of powerful
memory optimizations, including reordering, combining, and eliminating memory
accesses. These optimizations can lead to unexpected behavior in code that
violates the strict aliasing rules. For example:

```c++
  void advance(size_t *index, double *data) {
    double value = data[*index];
    /* Clang may assume that this store does not change the contents of `data`. */
    *index += 1;
    /* Clang may assume that this store does not change the contents of `index`. */
    data[*index] = value;
    /* Either of these facts may create significant optimization opportunities
     if Clang is able to inline this function. */
}
```

**`-fstrict-aliasing, -fno-strict-aliasing`**

Strict aliasing can be explicitly enabled with `-fstrict-aliasing` and
disabled with `-fno-strict-aliasing`. Windows MSVC platforms and UEFI
platforms default to `-fno-strict-aliasing`. Otherwise, Clang defaults
to `-fstrict-aliasing`. These options may also be affected by
`-Ofast`.

C and C++ specify slightly different rules for strict aliasing. To improve
language interoperability, Clang allows two types to alias if either language
would permit it. This includes applying the C++ similar types rule to C,
allowing `int **` to alias `int const * const *`. Clang also relaxes the
standard aliasing rules in the following ways:

- All integer types of the same size are permitted to alias each other,
  including signed and unsigned types.
- `void*` is permitted to alias any pointer type, `void**` is permitted to
  alias any pointer to pointer type, and so on.

Code which violates strict aliasing has undefined behavior. A program that
works in one version of Clang may not work in another because of changes to the
optimizer. Clang provides a `TypeSanitizer` to help detect
violations of the strict aliasing rules, but it is currently still experimental.
Code that is known to violate strict aliasing should generally be built with
`-fno-strict-aliasing` if the violation cannot be fixed.

Clang supports several ways to fix a violation of strict aliasing:

- L-values of the character types `char` and `unsigned char` (as well as
  other types, depending on the standard) are permitted to access objects of
  any type.
- Library functions such as `memcpy` and `memset` are specified as treating
  memory as characters and therefore are not limited by strict aliasing. If a
  value of one type must be reinterpreted as another (e.g. to read the bits of a
  floating-point number), use `memcpy` to copy the representation to an object
  of the destination type. This has no overhead over a direct l-value access
  because Clang should reliably optimize calls to these functions to use simple
  loads and stores when they are used with small constant sizes.
- The attribute `may_alias` can be added to a `typedef` to give l-values of
  that type the same aliasing power as the character types.

Clang makes a best effort to avoid obvious miscompilations from strict aliasing
by only considering type information when it cannot prove that two accesses must
refer to the same memory. However, it is not recommended that programmers
intentionally rely on this instead of using one of the solutions above because
it is too easy for the compiler's analysis to be blocked in surprising ways.

In Clang 20, Clang strengthened its implementation of strict aliasing for
accesses of pointer type. Previously, all accesses of pointer type were
permitted to alias each other, but Clang now distinguishes different pointers
by their pointee type, except as limited by the relaxations around qualifiers
and `void*` described above. The previous behavior of treating all pointers as
aliasing can be restored using `-fno-pointer-tbaa`.

### Profile Guided Optimization

Profile information enables better optimization. For example, knowing that a
branch is taken very frequently helps the compiler make better decisions when
ordering basic blocks. Knowing that a function `foo` is called more
frequently than another function `bar` helps the inliner. Optimization
levels `-O2` and above are recommended for use of profile guided optimization.

Clang supports profile guided optimization with two different kinds of
profiling. A sampling profiler can generate a profile with very low runtime
overhead, or you can build an instrumented version of the code that collects
more detailed profile information. Both kinds of profiles can provide execution
counts for instructions in the code and information on branches taken and
function invocation.

Regardless of which kind of profiling you use, be careful to collect profiles
by running your code with inputs that are representative of the typical
behavior. Code that is not exercised in the profile will be optimized as if it
is unimportant, and the compiler may make poor optimization choices for code
that is disproportionately used while profiling.

#### Differences Between Sampling and Instrumentation

Although both techniques are used for similar purposes, there are important
differences between the two:

1. Profile data generated with one cannot be used by the other, and there is no
   conversion tool that can convert one to the other. So, a profile generated
   via `-fprofile-generate` or `-fprofile-instr-generate` must be used with
   `-fprofile-use` or `-fprofile-instr-use`. Similarly, sampling profiles
   generated by external profilers must be converted and used with `-fprofile-sample-use`
   or `-fauto-profile`.
2. Instrumentation profile data can be used for code coverage analysis and
   optimization.
3. Sampling profiles can only be used for optimization. They cannot be used for
   code coverage analysis. Although it would be technically possible to use
   sampling profiles for code coverage, sample-based profiles are too
   coarse-grained for code coverage purposes; it would yield poor results.
4. Sampling profiles must be generated by an external tool. The profile
   generated by that tool must then be converted into a format that can be read
   by LLVM. The section on sampling profilers describes one of the supported
   sampling profile formats.

#### Using Sampling Profilers

Sampling profilers are used to collect runtime information, such as
hardware counters, while your application executes. They are typically
very efficient and do not incur a large runtime overhead. The
sample data collected by the profiler can be used during compilation
to determine what the most executed areas of the code are.

Using the data from a sample profiler requires some changes in the way
a program is built. Before the compiler can use profiling information,
the code needs to execute under the profiler. The following is the
usual build cycle when using sample profilers for optimization:

1. Build the code with source line table information. You can use all the
   usual build flags that you always build your application with. The only
   requirement is that DWARF debug info including source line information is
   generated. This DWARF information is important for the profiler to be able
   to map instructions back to source line locations. The usefulness of this
   DWARF information can be improved with the `-fdebug-info-for-profiling`
   and `-funique-internal-linkage-names` options.

   On Linux:

   ```console
   $ clang++ -O2 -gline-tables-only \
     -fdebug-info-for-profiling -funique-internal-linkage-names \
     code.cc -o code
   ```

   While MSVC-style targets default to CodeView debug information, DWARF debug
   information is required to generate source-level LLVM profiles. Use
   `-gdwarf` to include DWARF debug information:

   ```winbatch
   > clang-cl /O2 -gdwarf -gline-tables-only ^
     /clang:-fdebug-info-for-profiling /clang:-funique-internal-linkage-names ^
     code.cc /Fe:code -fuse-ld=lld /link /debug:dwarf
   ```

   [OPTIONAL] Pseudo instrumentation can be used as the anchor for accurate
   profile mapping with the `-fpseudo-probe-for-profiling` option.

   On Linux:

   ```console
   $ clang++ -O2 -gline-tables-only \
     -fpseudo-probe-for-profiling -funique-internal-linkage-names \
     code.cc -o code
   ```

   On Windows:

   ```winbatch
   > clang-cl /O2 -gdwarf -gline-tables-only ^
     -fpseudo-probe-for-profiling /clang:-funique-internal-linkage-names ^
     code.cc /Fe:code -fuse-ld=lld /link /debug:dwarf
   ```

**Note:** `-funique-internal-linkage-names`
generates unique names based on given command-line source file paths. If
your build system uses absolute source paths and these paths may change
between steps 1 and 4, then the uniqued function names may change and result
in unused profile data. Consider omitting this option in such cases.

2. Run the executable under a sampling profiler. The specific profiler
   you use does not really matter, as long as its output can be converted
   into the format that the LLVM optimizer understands.

   Two such profilers are the Linux Perf profiler
   (<https://perf.wiki.kernel.org/>) and Intel's Sampling Enabling Product (SEP),
   available as part of [Intel VTune](https://software.intel.com/content/www/us/en/develop/tools/oneapi/components/vtune-profiler.html).
   While Perf is Linux-specific, SEP can be used on Linux, Windows, and FreeBSD.

   The LLVM tool `llvm-profgen` can convert output of either Perf or SEP. An
   external project, [AutoFDO](https://github.com/google/autofdo), also
   provides a `create_llvm_prof` tool which supports Linux Perf output.

   When using Perf:

   ```console
   $ perf record -b -e BR_INST_RETIRED.NEAR_TAKEN:uppp ./code
   ```

   If the event above is unavailable, `branches:u` is probably next-best.

   Note the use of the `-b` flag. This tells Perf to use the Last Branch
   Record (LBR) to record call chains. While this is not strictly required,
   it provides better call information, which improves the accuracy of
   the profile data.

   When using SEP:

   ```console
   $ sep -start -out code.tb7 -ec BR_INST_RETIRED.NEAR_TAKEN:precise=yes:pdir -lbr no_filter:usr -perf-script brstack -app ./code
   ```

   This produces a `code.perf.data.script` output which can be used with
   `llvm-profgen`'s `--perfscript` input option.

3. Convert the collected profile data to LLVM's sample profile format. This is
   currently supported via the [AutoFDO](https://github.com/google/autofdo)
   converter `create_llvm_prof`. Once built and installed, you can convert
   the `perf.data` file to LLVM using the command:

   ```console
   $ create_llvm_prof --binary=./code --out=code.prof
   ```

   This will read `perf.data` and the binary file `./code` and emit
   the profile data in `code.prof`. Note that if you ran `perf`
   without the `-b` flag, you need to use `--use_lbr=false` when
   calling `create_llvm_prof`.

   Alternatively, the LLVM tool `llvm-profgen` can also be used to generate
   the LLVM sample profile:

   ```console
   $ llvm-profgen --binary=./code --output=code.prof --perfdata=perf.data
   ```

   Please note, `perf.data` must be collected with `-b` flag to Linux `perf`
   for the above step to work.

   When using SEP the output is in the textual format corresponding to
   `llvm-profgen --perfscript`. For example:

   ```console
   $ llvm-profgen --binary=./code --output=code.prof --perfscript=code.perf.data.script
   ```

4. Build the code again using the collected profile. This step feeds
   the profile back to the optimizers. This should result in a binary
   that executes faster than the original one. Note that you are not
   required to build the code with the exact same arguments that you
   used in the first step. The only requirement is that you build the code
   with the same debug info options and `-fprofile-sample-use`. `-gdwarf`
   and `-gline-tables-only` can be omitted if you do not need debug info
   in the final binary.

   On Linux:

   ```console
   $ clang++ -O2 \
     -fdebug-info-for-profiling -funique-internal-linkage-names \
     -fprofile-sample-use=code.prof code.cc -o code
   ```

   On Windows:

   ```winbatch
   > clang-cl /O2 ^
     /clang:-fdebug-info-for-profiling /clang:-funique-internal-linkage-names ^
     -fprofile-sample-use=code.prof code.cc /Fe:code
   ```

   [OPTIONAL] Pseudo instrumentation can be used as the anchor for accurate
   profile mapping with the `-fpseudo-probe-for-profiling` option.

   On Linux:

   ```console
   $ clang++ -O2 \
      -fpseudo-probe-for-profiling -funique-internal-linkage-names \
     -fprofile-sample-use=code.prof code.cc -o code
   ```

   On Windows:

   ```winbatch
   > clang-cl /O2 ^
     -fpseudo-probe-for-profiling /clang:-funique-internal-linkage-names ^
     -fprofile-sample-use=code.prof code.cc /Fe:code
   ```

   [OPTIONAL] Sampling-based profiles can have inaccuracies or missing block/
   edge counters. The profile inference algorithm (profi) can be used to infer
   missing blocks and edge counts, and improve the quality of profile data.
   Enable it with `-fsample-profile-use-profi`. For example, on Linux:

   ```console
   $ clang++ -fsample-profile-use-profi -O2 \
     -fdebug-info-for-profiling -funique-internal-linkage-names \
     -fprofile-sample-use=code.prof code.cc -o code
   ```

   On Windows:

   ```winbatch
   > clang-cl /clang:-fsample-profile-use-profi /O2 ^
     /clang:-fdebug-info-for-profiling /clang:-funique-internal-linkage-names ^
     -fprofile-sample-use=code.prof code.cc /Fe:code
   ```

##### Sample Profile Formats

Since external profilers generate profile data in a variety of custom formats,
the data generated by the profiler must be converted into a format that can be
read by the backend. LLVM supports three different sample profile formats:

1. ASCII text. This is the easiest one to generate. The file is divided into
   sections, which correspond to each of the functions with profile
   information. The format is described below. It can also be generated from
   the binary or gcov formats using the `llvm-profdata` tool.
2. Binary encoding. This uses a more efficient encoding that yields smaller
   profile files. This is the format generated by the `create_llvm_prof` tool
   in <https://github.com/google/autofdo>.
3. GCC encoding. This is based on the gcov format, which is accepted by GCC. It
   is only interesting in environments where GCC and Clang co-exist. This
   encoding is only generated by the `create_gcov` tool in
   <https://github.com/google/autofdo>. It can be read by LLVM and
   `llvm-profdata`, but it cannot be generated by either.

If you are using Linux Perf to generate sampling profiles, you can use the
conversion tool `create_llvm_prof` described in the previous section.
Otherwise, you will need to write a conversion tool that converts your
profiler's native format into one of these three.

##### Sample Profile Text Format

This section describes the ASCII text format for sampling profiles. It is,
arguably, the easiest one to generate. If you are interested in generating any
of the other two, consult the `ProfileData` library in LLVM's source tree
(specifically, `include/llvm/ProfileData/SampleProfReader.h`).

```console
function1:total_samples:total_head_samples
 offset1[.discriminator]: number_of_samples [fn1:num fn2:num ... ]
 offset2[.discriminator]: number_of_samples [fn3:num fn4:num ... ]
 ...
 offsetN[.discriminator]: number_of_samples [fn5:num fn6:num ... ]
 offsetA[.discriminator]: fnA:num_of_total_samples
  offsetA1[.discriminator]: number_of_samples [fn7:num fn8:num ... ]
  offsetA1[.discriminator]: number_of_samples [fn9:num fn10:num ... ]
  offsetB[.discriminator]: fnB:num_of_total_samples
   offsetB1[.discriminator]: number_of_samples [fn11:num fn12:num ... ]
```

This is a nested tree in which the indentation represents the nesting level
of the inline stack. There are no blank lines in the file. And the spacing
within a single line is fixed. Additional spaces will result in an error
while reading the file.

Any line starting with the '#' character is completely ignored.

Inlined calls are represented with indentation. The Inline stack is a
stack of source locations in which the top of the stack represents the
leaf function, and the bottom of the stack represents the actual
symbol to which the instruction belongs.

Function names must be mangled in order for the profile loader to
match them in the current translation unit. The two numbers in the
function header specify how many total samples were accumulated in the
function (first number), and the total number of samples accumulated
in the prologue of the function (second number). This head sample
count provides an indicator of how frequently the function is invoked.

There are two types of lines in the function body.

- Sampled line represents the profile information of a source location.
  `offsetN[.discriminator]: number_of_samples [fn5:num fn6:num ... ]`
- Callsite line represents the profile information of an inlined callsite.
  `offsetA[.discriminator]: fnA:num_of_total_samples`

Each sampled line may contain several items. Some are optional (marked
below):

1. Source line offset. This number represents the line number
   in the function where the sample was collected. The line number is
   always relative to the line where symbol of the function is
   defined. So, if the function has its header at line 280, the offset
   13 is at line 293 in the file.

   Note that this offset should never be a negative number. This could
   happen in cases like macros. The debug machinery will register the
   line number at the point of macro expansion. So, if the macro was
   expanded in a line before the start of the function, the profile
   converter should emit a 0 as the offset (this means that the optimizers
   will not be able to associate a meaningful weight to the instructions
   in the macro).

2. [OPTIONAL] Discriminator. This is used if the sampled program
   was compiled with DWARF discriminator support
   (<http://wiki.dwarfstd.org/index.php?title=Path_Discriminators>).
   DWARF discriminators are unsigned integer values that allow the
   compiler to distinguish between multiple execution paths on the
   same source line location.

   For example, consider the line of code `if (cond) foo(); else bar();`.
   If the predicate `cond` is true 80% of the time, then the edge
   into function `foo` should be considered to be taken most of the
   time. But both calls to `foo` and `bar` are at the same source
   line, so a sample count at that line is not sufficient. The
   compiler needs to know which part of that line is taken more
   frequently.

   This is what discriminators provide. In this case, the calls to
   `foo` and `bar` will be at the same line, but will have
   different discriminator values. This allows the compiler to correctly
   set edge weights into `foo` and `bar`.

3. Number of samples. This is an integer quantity representing the
   number of samples collected by the profiler at this source
   location.

4. [OPTIONAL] Potential call targets and samples. If present, this
   line contains a call instruction. This models both direct and
   number of samples. For example,

   ```console
   130: 7  foo:3  bar:2  baz:7
   ```

   The above means that at relative line offset 130 there is a call
   instruction that calls one of `foo()`, `bar()` and `baz()`,
   with `baz()` being the relatively more frequently called target.

As an example, consider a program with the call chain `main -> foo -> bar`.
When built with optimizations enabled, the compiler may inline the
calls to `bar` and `foo` inside `main`. The generated profile
could then be something like this:

```console
main:35504:0
1: _Z3foov:35504
  2: _Z32bari:31977
  1.1: 31977
2: 0
```

This profile indicates that there were a total of 35,504 samples
collected in main. All of those were at line 1 (the call to `foo`).
Of those, 31,977 were spent inside the body of `bar`. The last line
of the profile (`2: 0`) corresponds to line 2 inside `main`. No
samples were collected there.

#### Profiling with Instrumentation

Clang also supports profiling via instrumentation. This requires building a
special instrumented version of the code and has some runtime
overhead during the profiling, but it provides more detailed results than a
sampling profiler. It also provides reproducible results, at least to the
extent that the code behaves consistently across runs.

Clang supports two types of instrumentation: frontend-based and IR-based.
Frontend-based instrumentation can be enabled with the option `-fprofile-instr-generate`,
and IR-based instrumentation can be enabled with the option `-fprofile-generate`.
For best performance with PGO, IR-based instrumentation should be used. It has
the benefits of lower instrumentation overhead, smaller raw profile size, and
better runtime performance. Frontend-based instrumentation, on the other hand,
has better source correlation, so it should be used with source line-based
coverage testing.

After inlining, the `-fcs-profile-generate` option inserts additional
instrumentation to collect context-sensitive profile information. It can be
used without an existing profile that has been collected using `-fprofile-generate`.
However, it is common to merge the profiles generated from each option. A worked
example is given when discussing `-fcs-profile-generate` further.

Here are the steps for using profile guided optimization with
instrumentation:

1. Build an instrumented version of the code by compiling and linking with the
   `-fprofile-generate` or `-fprofile-instr-generate` option.

   ```console
   $ clang++ -O2 -fprofile-instr-generate code.cc -o code
   ```

2. Run the instrumented executable with inputs that reflect the typical usage.
   By default, the profile data will be written to a `default.profraw` file
   in the current directory. You can override that default by using option
   `-fprofile-instr-generate=` or by setting the `LLVM_PROFILE_FILE`
   environment variable to specify an alternate file. If non-default file name
   is specified by both the environment variable and the command line option,
   the environment variable takes precedence. The file name pattern specified
   can include different modifiers: `%p`, `%h`, `%m`, `%b`, `%t`, and
   `%c`.

   Any instance of `%p` in that file name will be replaced by the process
   ID, so that you can easily distinguish the profile output from multiple
   runs.

   ```console
   $ LLVM_PROFILE_FILE="code-%p.profraw" ./code
   ```

   The modifier `%h` can be used in scenarios where the same instrumented
   binary is run in multiple different host machines dumping profile data
   to a shared network based storage. The `%h` specifier will be substituted
   with the hostname so that profiles collected from different hosts do not
   clobber each other.

   While the use of `%p` specifier can reduce the likelihood for the profiles
   dumped from different processes to clobber each other, such clobbering can still
   happen because of the `pid` re-use by the OS. Another side-effect of using
   `%p` is that the storage requirement for raw profile data files is greatly
   increased. To avoid issues like this, the `%m` specifier can used in the profile
   name. When this specifier is used, the profiler runtime will substitute `%m`
   with an integer identifier associated with the instrumented binary. Additionally,
   multiple raw profiles dumped from different processes that share a file system (can be
   on different hosts) will be automatically merged by the profiler runtime during the
   dumping. If the program links in multiple instrumented shared libraries, each library
   will dump the profile data into its own profile data file (with its integer
   id embedded in the profile name). Note that the merging enabled by `%m` is for raw
   profile data generated by profiler runtime. The resulting merged "raw" profile data
   file still needs to be converted to a different format expected by the compiler (
   see step 3 below).

   ```console
   $ LLVM_PROFILE_FILE="code-%m.profraw" ./code
   ```

   Although rare, binary signatures used by the `%m` specifier can have
   collisions. In this case, the `%b` specifier, which expands to the binary
   ID (build ID in ELF and COFF), can be added. To use it, the program should be
   compiled with the build ID linker option (`--build-id` for GNU ld or LLD,
   `/build-id` for lld-link on Windows). Linux, Windows and AIX are supported.

   See [this](SourceBasedCodeCoverage.md#running-the-instrumented-program) section
   about the `%t`, and `%c` modifiers.

3. Combine profiles from multiple runs and convert the "raw" profile format to
   the input expected by clang. Use the `merge` command of the
   `llvm-profdata` tool to do this.

   ```console
   $ llvm-profdata merge -output=code.profdata code-*.profraw
   ```

   Note that this step is necessary even when there is only one "raw" profile,
   since the merge operation also changes the file format.

4. Build the code again using the `-fprofile-use` or `-fprofile-instr-use`
   option to specify the collected profile data.

   ```console
   $ clang++ -O2 -fprofile-instr-use=code.profdata code.cc -o code
   ```

   You can repeat step 4 as often as you like without regenerating the
   profile. As you make changes to your code, clang may no longer be able to
   use the profile data. It will warn you when this happens.

Note that `-fprofile-use` option is semantically equivalent to
its GCC counterpart, it *does not* handle profile formats produced by GCC.
Both `-fprofile-use` and `-fprofile-instr-use` accept profiles in the
indexed format, regardeless whether it is produced by frontend or the IR pass.

**`-fprofile-generate[=<dirname>]`**

The `-fprofile-generate` and `-fprofile-generate=` flags will use
an alternative instrumentation method for profile generation. When
given a directory name, it generates the profile file
`default_%m.profraw` in the directory named `dirname` if specified.
If `dirname` does not exist, it will be created at runtime. `%m` specifier
will be substituted with a unique id documented in step 2 above. In other words,
with `-fprofile-generate[=<dirname>]` option, the "raw" profile data automatic
merging is turned on by default, so there will no longer any risk of profile
clobbering from different running processes.  For example,

```console
$ clang++ -O2 -fprofile-generate=yyy/zzz code.cc -o code
```

When `code` is executed, the profile will be written to the file
`yyy/zzz/default_xxxx.profraw`.

To generate the profile data file with the compiler readable format, the
`llvm-profdata` tool can be used with the profile directory as the input:

```console
$ llvm-profdata merge -output=code.profdata yyy/zzz/
```

If the user wants to turn off the auto-merging feature, or simply override the
the profile dumping path specified at command line, the environment variable
`LLVM_PROFILE_FILE` can still be used to override
the directory and filename for the profile file at runtime.
To override the path and filename at compile time, use
`-Xclang -fprofile-instrument-path=/path/to/file_pattern.profraw`.

**`-fcs-profile-generate[=<dirname>]`**

The `-fcs-profile-generate` and `-fcs-profile-generate=` flags will use
the same IR instrumentation method as the `-fprofile-generate` and
`-fprofile-generate=` flags, but insert instrumentation after inlining. This
collects the context-sensitive information in the profile. They cannot be used
together with the `-fprofile-generate` and `-fprofile-generate=` flags in the
same compiler invocation. They are typically used in conjunction with
the `-fprofile-use` flag. The profiles generated by `-fcs-profile-generate`
and `-fprofile-generate` can be merged by llvm-profdata to produce
a context-sensitive PGO optimized executable. A worked example
of this two-stage profiling workflow is described below:

The first stage is to compile and run an executable with IR instrumentation to
produce a base profile using the `-fprofile-generate` option, which is stored
in `profiles/base/` in the example below. `llvm-profdata` is used to convert
the raw profile data into a readable format for Clang.

```console
# General form: clang++ -O2 -fprofile-generate=<pathToBaseProfile> <source> -o <executable>
$ clang++ -O2 -fprofile-generate=profiles/base main.cpp -o main-base
$ ./main-base
$ llvm-profdata merge profiles/base/ -o base.profdata
```

The converted profile, `base.profdata`, above, will be
outputted into the current directory. At this stage, the next step is
to produce an instrumented build of the source code with context-sensitive
instrumentation. This can be done using the `-fcs-profile-generate` option.

We still use the base profile collected using the IR instrumentation
because it is used to guide inlining decisions, which can then be used by the
context-sensitive instrumentation to generate a context-sensitive profile.

```console
# General form: clang++ -O2 -fprofile-use=<baseProfile> -fcs-profile-generate=<pathToCSProfile> <source> -o <executable>
$ clang++ -O2 -fprofile-use=base.profdata -fcs-profile-generate=profiles/cs/ main.cpp -o main-cs
```

Running this executable allows us to collect the context-sensitive
profile information. In this example, the profile will be written
to `profiles/cs/`.

```console
$ ./main-cs
```

When using profiles collected using both the `-fprofile-generate` and
`-fcs-profile-generate` options, they must be merged into one profile.
This is because they provide information for different stages of the
compilation pipeline. It should be noted that the combined profile
will be written into the current directory.

```console
$ llvm-profdata merge base.profdata profiles/cs/ -o combined.profdata
```

Using this new profile, we can compile the final optimized executable
with CSPGO optimization using the `-fprofile-use` option. The command
below will ensure that the compilation uses the base profile before
inlining and the context-sensitive profile after inlining.

```console
$ clang++ -O2 -fprofile-use=combined.profdata main.cpp -o main-final
```

**`-fprofile-use[=<pathname>]`**

Without any other arguments, `-fprofile-use` behaves identically to
`-fprofile-instr-use`. Otherwise, if `pathname` is the full path to a
profile file, it reads from that file. If `pathname` is a directory name,
it reads from `pathname/default.profdata`.

**`-fprofile-update[=<method>]`**

The default is `single`, which uses non-atomic increments. The counters can
be inaccurate under thread contention. `atomic` uses atomic increments which
is accurate but has overhead. `prefer-atomic` will be transformed to `atomic`
when supported by the target, or `single` otherwise.

When `-fsanitize=thread` is used with `-fprofile-instr-generate`,
`-fprofile-generate` or `-fcs-profile-generate`, counter updates in
functions instrumented by ThreadSanitizer default to `atomic`. Explicitly
specifying `-fprofile-update=single` overrides this, and Clang emits a
warning as non-atomic counter updates may be reported as data races.

**`-fprofile-continuous`**

Enables the continuous instrumentation profiling where profile counter updates
are continuously synced to a file. This option sets any necessary modifiers
(currently `%c`) in the default profile filename and passes any necessary
flags to the middle-end to support this mode. Value profiling is not supported
in continuous mode.

```console
$ clang++ -O2 -fprofile-generate -fprofile-continuous code.cc -o code
```

Running `./code` will collect the profile and write it to the
`default_xxxx.profraw` file. However, if `./code` abruptly terminates or
does not call `exit()`, in continuous mode the profile collected up to the
point of termination will be available in `default_xxxx.profraw` while in
the non-continuous mode, no profile file is generated.

**`-ftemporal-profile`**

Enables the temporal profiling extension for IRPGO to improve startup time by
reducing `.text` section page faults. To do this, we instrument function
timestamps to measure when each function is called for the first time and use
this data to generate a function order to improve startup.

The profile is generated as normal.

```console
$ clang++ -O2 -fprofile-generate -ftemporal-profile code.cc -o code
$ ./code
$ llvm-profdata merge -o code.profdata yyy/zzz
```

Using the resulting profile, we can generate a function order to pass to the
linker via `--symbol-ordering-file` for ELF or `-order_file` for Mach-O.

```console
$ llvm-profdata order code.profdata -o code.orderfile
$ clang++ -O2 -Wl,--symbol-ordering-file=code.orderfile code.cc -o code
```

Or the profile can be passed to LLD directly.

```console
$ clang++ -O2 -fuse-ld=lld -Wl,--irpgo-profile=code.profdata,--bp-startup-sort=function code.cc -o code
```

For more information, please read the RFC:
https://discourse.llvm.org/t/rfc-temporal-profiling-extension-for-irpgo/68068

#### Fine Tuning Profile Collection

The PGO infrastructure provides user program knobs to fine tune profile
collection. Specifically, the PGO runtime provides the following functions
that can be used to control the regions in the program where profiles should
be collected.

- `void __llvm_profile_set_filename(const char *Name)`: changes the name of
  the profile file to `Name`.
- `void __llvm_profile_reset_counters(void)`: resets all counters to zero.
- `int __llvm_profile_dump(void)`: write the profile data to disk.

For example, the following pattern can be used to skip profiling program
initialization, profile two specific hot regions, and skip profiling program
cleanup:

```c
int main() {
  initialize();

  // Reset all profile counters to 0 to omit profile collected during
  // initialize()'s execution.
  __llvm_profile_reset_counters();
  ... hot region 1
  // Dump the profile for hot region 1.
  __llvm_profile_set_filename("region1.profraw");
  __llvm_profile_dump();

  // Reset counters before proceeding to hot region 2.
  __llvm_profile_reset_counters();
  ... hot region 2
  // Dump the profile for hot region 2.
  __llvm_profile_set_filename("region2.profraw");
  __llvm_profile_dump();

  // Since the profile has been dumped, no further profile data
  // will be collected beyond the above __llvm_profile_dump().
  cleanup();
  return 0;
}
```

These APIs' names can be introduced to user programs in two ways.
They can be declared as weak symbols on platforms which support
treating weak symbols as `null` during linking. For example, the user can
have

```c
__attribute__((weak)) int __llvm_profile_dump(void);

// Then later in the same source file
if (__llvm_profile_dump)
  if (__llvm_profile_dump() != 0) { ... }
// The first if condition tests if the symbol is actually defined.
// Profile dumping only happens if the symbol is defined. Hence,
// the user program works correctly during normal (not profile-generate)
// executions.
```

Alternatively, the user program can include the header
`profile/instr_prof_interface.h`, which contains the API names. For example,

```c
#include "profile/instr_prof_interface.h"

// Then later in the same source file
if (__llvm_profile_dump() != 0) { ... }
```

The user code does not need to check if the API names are defined, because
these names are automatically replaced by `(0)` or the equivalence of noop
if the `clang` is not compiling for profile generation.

Such replacement can happen because `clang` adds one of two macros depending
on the `-fprofile-generate` and the `-fprofile-use` flags.

- `__LLVM_INSTR_PROFILE_GENERATE`: defined when one of
  `-fprofile[-instr]-generate`/`-fcs-profile-generate` is in effect.
- `__LLVM_INSTR_PROFILE_USE`: defined when one of
  `-fprofile-use`/`-fprofile-instr-use` is in effect.

The two macros can be used to provide more flexibility so a user program
can execute code specifically intended for profile generate or profile use.
For example, a user program can have special logging during profile generate:

```c
#if __LLVM_INSTR_PROFILE_GENERATE
expensive_logging_of_full_program_state();
#endif
```

The logging is automatically excluded during a normal build of the program,
hence it does not impact performance during a normal execution.

It is advised to use such fine tuning only in a program's cold regions. The weak
symbols can introduce extra control flow (the `if` checks), while the macros
(hence declarations they guard in `profile/instr_prof_interface.h`)
can change the control flow of the functions that use them between profile
generation and profile use (which can lead to discarded counters in such
functions). Using these APIs in the program's cold regions introduces less
overhead and leads to more optimized code.

#### Disabling Instrumentation

In certain situations, it may be useful to disable profile generation or use
for specific files in a build, without affecting the main compilation flags
used for the other files in the project.

In these cases, you can use the flag `-fno-profile-instr-generate` (or
`-fno-profile-generate`) to disable profile generation, and
`-fno-profile-instr-use` (or `-fno-profile-use`) to disable profile use.

Note that these flags should appear after the corresponding profile
flags to have an effect.

**Note:** When none of the translation units inside a binary is instrumented, in the
case of Fuchsia the profile runtime will not be linked into the binary and
no profile will be produced, while on other platforms the profile runtime
will be linked and profile will be produced but there will not be any
counters.

#### Instrumenting only selected files or functions

Sometimes it's useful to only instrument certain files or functions. For
example in automated testing infrastructure, it may be desirable to only
instrument files or functions that were modified by a patch to reduce the
overhead of instrumenting a full system.

This can be done using the `-fprofile-list` option.

**`-fprofile-list=<pathname>`**

This option can be used to apply profile instrumentation only to selected
files or functions. `pathname` should point to a file in the
`SanitizerSpecialCaseList` format which selects which files and
functions to instrument.

```console
$ clang++ -O2 -fprofile-instr-generate -fprofile-list=fun.list code.cc -o code
```

The option can be specified multiple times to pass multiple files.

```console
$ clang++ -O2 -fprofile-instr-generate -fcoverage-mapping -fprofile-list=fun.list -fprofile-list=code.list code.cc -o code
```

Supported sections are `[clang]`, `[llvm]`, `[csllvm]`, and `[sample-coldcov]` representing
clang PGO, IRPGO, CSIRPGO and sample PGO based cold function coverage, respectively. Supported prefixes
are `function` and `source`. Supported categories are `allow`, `skip`, and `forbid`.
`skip` adds the `skipprofile` attribute while `forbid` adds the
`noprofile` attribute to the appropriate function. Use
`default:<allow|skip|forbid>` to specify the default category.

```console
$ cat fun.list
# The following cases are for clang instrumentation.
[clang]

# We might not want to profile functions that are inlined in many places.
function:inlinedLots=skip

# We want to forbid profiling where it might be dangerous.
source:lib/unsafe/*.cc=forbid

# Otherwise we allow profiling.
default:allow
```

##### Older Prefixes

An older format is also supported, but it is only able to add the
`noprofile` attribute.
To filter individual functions or entire source files use `fun:<name>` or
`src:<file>` respectively. To exclude a function or a source file, use
`!fun:<name>` or `!src:<file>` respectively. The format also supports
wildcard expansion. The compiler generated functions are assumed to be located
in the main source file. It is also possible to restrict the filter to a
particular instrumentation type by using a named section.

```none
# all functions whose name starts with foo will be instrumented.
fun:foo*

# except for foo1 which will be excluded from instrumentation.
!fun:foo1

# every function in path/to/foo.cc will be instrumented.
src:path/to/foo.cc

# bar will be instrumented only when using backend instrumentation.
# Recognized section names are clang, llvm and csllvm.
[llvm]
fun:bar
```

When the file contains only excludes, all files and functions except for the
excluded ones will be instrumented. Otherwise, only the files and functions
specified will be instrumented.

#### Instrument function groups

Sometimes it is desirable to minimize the size overhead of instrumented
binaries. One way to do this is to partition functions into groups and only
instrument functions in a specified group. This can be done using the
`-fprofile-function-groups` and `-fprofile-selected-function-group` options.

**`-fprofile-function-groups=<N>, -fprofile-selected-function-group=<i>`**

The following uses 3 groups

```console
$ clang++ -Oz -fprofile-generate=group_0/ -fprofile-function-groups=3 -fprofile-selected-function-group=0 code.cc -o code.0
$ clang++ -Oz -fprofile-generate=group_1/ -fprofile-function-groups=3 -fprofile-selected-function-group=1 code.cc -o code.1
$ clang++ -Oz -fprofile-generate=group_2/ -fprofile-function-groups=3 -fprofile-selected-function-group=2 code.cc -o code.2
```

After collecting raw profiles from the three binaries, they can be merged into
a single profile like normal.

```console
$ llvm-profdata merge -output=code.profdata group_*/*.profraw
```

#### Profile remapping

When the program is compiled after a change that affects many symbol names,
pre-existing profile data may no longer match the program. For example:

- switching from libstdc++ to libc++ will result in the mangled names of all
  functions taking standard library types to change
- renaming a widely-used type in C++ will result in the mangled names of all
  functions that have parameters involving that type to change
- moving from a 32-bit compilation to a 64-bit compilation may change the
  underlying type of `size_t` and similar types, resulting in changes to
  manglings

Clang allows use of a profile remapping file to specify that such differences
in mangled names should be ignored when matching the profile data against the
program.

**`-fprofile-remapping-file=<file>`**

Specifies a file containing profile remapping information, that will be
used to match mangled names in the profile data to mangled names in the
program.

The profile remapping file is a text file containing lines of the form

```text
fragmentkind fragment1 fragment2
```

where `fragmentkind` is one of `name`, `type`, or `encoding`,
indicating whether the following mangled name fragments are
\<[name](https://itanium-cxx-abi.github.io/cxx-abi/abi.html#mangle.name)>s,
\<[type](https://itanium-cxx-abi.github.io/cxx-abi/abi.html#mangle.type)>s, or
\<[encoding](https://itanium-cxx-abi.github.io/cxx-abi/abi.html#mangle.encoding)>s,
respectively.
Blank lines and lines starting with `#` are ignored.

For convenience, built-in \<substitution>s such as `St` and `Ss`
are accepted as \<name>s (even though they technically are not \<name>s).

For example, to specify that `absl::string_view` and `std::string_view`
should be treated as equivalent when matching profile data, the following
remapping file could be used:

```text
# absl::string_view is considered equivalent to std::string_view
type N4absl11string_viewE St17basic_string_viewIcSt11char_traitsIcEE

# std:: might be std::__1:: in libc++ or std::__cxx11:: in libstdc++
name 3std St3__1
name 3std St7__cxx11
```

Matching profile data using a profile remapping file is supported on a
best-effort basis. For example, information regarding indirect call targets is
currently not remapped. For best results, you are encouraged to generate new
profile data matching the updated program, or to remap the profile data
using the `llvm-cxxmap` and `llvm-profdata merge` tools.

**Note:** Profile data remapping is currently only supported for C++ mangled names
following the Itanium C++ ABI mangling scheme. This covers all C++ targets
supported by Clang other than Windows.

### GCOV-based Profiling

GCOV is a test coverage program, it helps to know how often a line of code
is executed. When instrumenting the code with `--coverage` option, some
counters are added for each edge linking basic blocks.

At compile time, gcno files are generated containing information about
blocks and edges between them. At runtime the counters are incremented and at
exit the counters are dumped in gcda files.

The tool `llvm-cov gcov` will parse gcno, gcda and source files to generate
a report `.c.gcov`.

**`-fprofile-filter-files=[regexes]`**

Define a list of regexes separated by a semi-colon.
If a file name matches any of the regexes then the file is instrumented.

```console
$ clang --coverage -fprofile-filter-files=".*\.c$" foo.c
```

For example, this will only instrument files finishing with `.c`, skipping `.h` files.

**`-fprofile-exclude-files=[regexes]`**

Define a list of regexes separated by a semi-colon.
If a file name doesn't match all the regexes then the file is instrumented.

```console
$ clang --coverage -fprofile-exclude-files="^/usr/include/.*$" foo.c
```

For example, this will instrument all the files except the ones in `/usr/include`.

If both options are used then a file is instrumented if its name matches any
of the regexes from `-fprofile-filter-list` and doesn't match all the regexes
from `-fprofile-exclude-list`.

```console
$ clang --coverage -fprofile-exclude-files="^/usr/include/.*$" \
        -fprofile-filter-files="^/usr/.*$"
```

In that case `/usr/foo/oof.h` is instrumented since it matches the filter regex and
doesn't match the exclude regex, but `/usr/include/foo.h` doesn't since it matches
the exclude regex.

### Controlling Debug Information

#### Controlling Size of Debug Information

Debug info kind generated by Clang can be set by one of the flags listed
below. If multiple flags are present, the last one is used.

**`-g0`**

Don't generate any debug info (default).

**`-gline-tables-only`**

Generate line number tables only.

This kind of debug info allows to obtain stack traces with function names,
file names and line numbers (by such tools as `gdb` or `addr2line`).  It
doesn't contain any other data (e.g. description of local variables or
function parameters).

**`-fstandalone-debug`**

Clang supports a number of optimizations to reduce the size of debug
information in the binary. They work based on the assumption that
the debug type information can be spread out over multiple
compilation units.  Specifically, the optimizations are:

- will not emit type definitions for types that are not needed by a
 module and could be replaced with a forward declaration.
- will only emit type info for a dynamic C++ class in the module that
 contains the vtable for the class.
- will only emit type info for a C++ class (non-trivial, non-aggregate)
 in the modules that contain a definition for one of its constructors.
- will only emit type definitions for types that are the subject of explicit
 template instantiation declarations in the presence of an explicit
 instantiation definition for the type.

The **-fstandalone-debug** option turns off these optimizations.
This is useful when working with 3rd-party libraries that don't come
with debug information.  Note that Clang will never emit type
information for types that are not referenced at all by the program.

**`-fno-standalone-debug`**

On Darwin **-fstandalone-debug** is enabled by default. The
**-fno-standalone-debug** option can be used to get to turn on the
vtable-based optimization described above.

**`-g`**

Generate complete debug info.

**`-feliminate-unused-debug-types`**

By default, Clang does not emit type information for types that are defined
but not used in a program. To retain the debug info for these unused types,
the negation **-fno-eliminate-unused-debug-types** can be used.
This can be particularly useful on Windows, when using NATVIS files that
can reference const symbols that would otherwise be stripped, even in full
debug or standalone debug modes.

#### Controlling Macro Debug Info Generation

Debug info for C preprocessor macros increases the size of debug information in
the binary. Macro debug info generated by Clang can be controlled by the flags
listed below.

**`-fdebug-macro`**

Generate debug info for preprocessor macros. This flag is discarded when
**-g0** is enabled.

**`-fno-debug-macro`**

Do not generate debug info for preprocessor macros (default).

#### Controlling Debugger "Tuning"

While Clang generally emits standard DWARF debug info (<http://dwarfstd.org>),
different debuggers may know how to take advantage of different specific DWARF
features. You can "tune" the debug info for one of several different debuggers.

**`-ggdb, -glldb, -gsce, -gdbx`**

Tune the debug info for the `gdb`, `lldb`, Sony PlayStation®
debugger, or `dbx`, respectively. Each of these options implies **-g**.
(Therefore, if you want both **-gline-tables-only** and debugger tuning, the
tuning option must come first.)

### Controlling LLVM IR Output

#### Controlling Value Names in LLVM IR

Emitting value names in LLVM IR increases the size and verbosity of the IR.
By default, value names are only emitted in assertion-enabled builds of Clang.
However, when reading IR it can be useful to re-enable the emission of value
names to improve readability.

**`-fdiscard-value-names`**

Discard value names when generating LLVM IR.

**`-fno-discard-value-names`**

Do not discard value names when generating LLVM IR. This option can be used
to re-enable names for release builds of Clang.

### Comment Parsing Options

Clang parses Doxygen and non-Doxygen style documentation comments and attaches
them to the appropriate declaration nodes. By default, it only parses
Doxygen-style comments and ignores ordinary comments starting with `//` and
`/*`.

**`-Wdocumentation`**

Emit warnings about use of documentation comments.  This warning group is off
by default.

This includes checking that `\param` commands name parameters that actually
present in the function signature, checking that `\returns` is used only on
functions that actually return a value etc.

**`-Wno-documentation-unknown-command`**

Don't warn when encountering an unknown Doxygen command.

**`-fparse-all-comments`**

Parse all comments as documentation comments (including ordinary comments
starting with `//` and `/*`).

**`-fcomment-block-commands=[commands]`**

Define custom documentation commands as block commands.  This allows Clang to
construct the correct AST for these custom commands, and silences warnings
about unknown commands.  Several commands must be separated by a comma
*without trailing space*; e.g. `-fcomment-block-commands=foo,bar` defines
custom commands `\foo` and `\bar`.

It is also possible to use `-fcomment-block-commands` several times; e.g.
`-fcomment-block-commands=foo -fcomment-block-commands=bar` does the same
as above.

### CCC_OVERRIDE_OPTIONS

The environment variable `CCC_OVERRIDE_OPTIONS` can be used to edit clang's
command line arguments. The value of this variable is a space-separated list of
edits to perform. The edits are applied in the order in which they appear in
`CCC_OVERRIDE_OPTIONS`. Each edit should be one of the following forms:

- `#`: Silence information about the changes to the command line arguments.
- `^FOO`: Add `FOO` as a new argument at the beginning of the command line
  right after the name of the compiler executable.
- `+FOO`: Add `FOO` as a new argument at the end of the command line.
- `s/XXX/YYY/`: Substitute the regular expression `XXX` with `YYY` in the
  command line.
- `xOPTION`: Removes all instances of the literal argument `OPTION`.
- `XOPTION`: Removes all instances of the literal argument `OPTION`, and the
  following argument.
- `Ox`: Removes all flags matching `O` or `O[sz0-9]` and adds `Ox` at
  the end of the command line.

This environment variable does not affect the options added by the config files.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
