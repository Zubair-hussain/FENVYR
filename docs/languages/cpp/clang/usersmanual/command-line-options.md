# Clang Compiler User's Manual: Command Line Options

This section is generally an index into other sections. It does not go
into depth on the ones that are covered by other sections. However, the
first part introduces the language selection and other high level
options like `-c`, `-g`, etc.

### Options to Control Error and Warning Messages

**`-Werror`**

Turn warnings into errors.

% This is in plain monospaced font because it generates the same label as

% -Werror, and Sphinx complains.

**`-Werror=foo`**

Turn warning "foo" into an error.

**`-Wno-error=foo`**

Turn warning "foo" into a warning even if `-Werror` is specified.

**`-Wfoo`**

Enable warning "foo".
See the `diagnostics reference` for a complete
list of the warning flags that can be specified in this way.

**`-Wno-foo`**

Disable warning "foo".

**`-w`**

Disable all warning diagnostics. Errors are still emitted.

**`-Weverything`**

`Enable all diagnostics.`

**`-pedantic`**

Warn on language extensions.

**`-pedantic-errors`**

Error on language extensions.

**`-Wsystem-headers`**

Enable warnings from system headers.

**`-ferror-limit=123`**

Stop emitting diagnostics after 123 errors have been produced. The default is
20, and the error limit can be disabled with `-ferror-limit=0`.

**`-ftemplate-backtrace-limit=123`**

Only emit up to 123 template instantiation notes within the template
instantiation backtrace for a single warning or error. The default is 10, and
the limit can be disabled with `-ftemplate-backtrace-limit=0`.

**`--warning-suppression-mappings=foo.txt`**

`Suppress certain diagnostics for certain files.`

#### Formatting of Diagnostics

Clang aims to produce beautiful diagnostics by default, particularly for
new users that first come to Clang. However, different people have
different preferences, and sometimes Clang is driven not by a human,
but by a program that wants consistent and easily parsable output. For
these cases, Clang provides a wide range of options to control the exact
output format of the diagnostics that it generates.

**`-f[no-]show-column`**

Print column number in diagnostic.

This option, which defaults to on, controls whether or not Clang
prints the column number of a diagnostic. For example, when this is
enabled, Clang will print something like:

```
test.c:28:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
       //

```
When this is disabled, Clang will print "test.c:28: warning..." with
no column number.

The printed column numbers count bytes from the beginning of the
line; take care if your source contains multibyte characters.

**`-f[no-]show-source-location`**

Print source file/line/column information in diagnostic.

This option, which defaults to on, controls whether or not Clang
prints the filename, line number and column number of a diagnostic.
For example, when this is enabled, Clang will print something like:

```
test.c:28:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
       //

```
When this is disabled, Clang will not print the "test.c:28:8: "
part.

**`-f[no-]caret-diagnostics`**

Print source line and ranges from source code in diagnostic.
This option, which defaults to on, controls whether or not Clang
prints the source line, source ranges, and caret when emitting a
diagnostic. For example, when this is enabled, Clang will print
something like:

```
test.c:28:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
       //
```

**`-f[no-]color-diagnostics`**

This option, which defaults to on when a color-capable terminal is
detected, controls whether or not Clang prints diagnostics in color.

When this option is enabled, Clang will use colors to highlight
specific parts of the diagnostic, e.g.,

When this is disabled, Clang will just print:

```
test.c:2:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
       //

```
If the `NO_COLOR` environment variable is defined and not empty
(regardless of value), color diagnostics are disabled. If `NO_COLOR` is
defined and `-fcolor-diagnostics` is passed on the command line, Clang
will honor the command line argument.

**`-fansi-escape-codes`**

Controls whether ANSI escape codes are used instead of the Windows Console
API to output colored diagnostics. This option is only used on Windows and
defaults to off.

**`-fdiagnostics-format=clang/msvc/vi/sarif`**

Changes diagnostic output format to better match IDEs and command line tools.

This option controls the output format of the filename, line number,
and column printed in diagnostic messages. The options, and their
effect on formatting a simple conversion diagnostic, follow:

- **clang** (default):

  ```
  t.c:3:11: warning: conversion specifies type 'char *' but the argument has type 'int'
  ```

- **msvc**:

  ```
  t.c(3,11) : warning: conversion specifies type 'char *' but the argument has type 'int'
  ```

- **vi**:

  ```
  t.c +3:11: warning: conversion specifies type 'char *' but the argument has type 'int'
  ```

- **sarif**: Emit diagnostics as a [SARIF](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html) JSON
  document. SARIF diagnostics are written to standard error.

  `-Wno-sarif-format-unstable -fno-caret-diagnostics` can be added to disable extraeneous
  prints if a standalone JSON file is desired.

  ```console
  clang -fdiagnostics-format=sarif -Wno-sarif-format-unstable -fno-caret-diagnostics t.c 2> diagnostics.sarif
  ```

  The SARIF diagnostic format is currently unstable.

**`-fdiagnostics-absolute-paths`**

Print absolute paths in diagnostics.

This option is useful when a diagnostic consumer does not share Clang's current
working directory. It resolves symbolic links before printing paths.

**`-f[no-]diagnostics-show-option`**

Enable `[-Woption]` information in diagnostic line.

This option, which defaults to on, controls whether or not Clang
prints the associated `warning group`
option name when outputting a warning diagnostic. For example, in
this output:

```
test.c:28:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
       //
```

Passing **-fno-diagnostics-show-option** will prevent Clang from
printing the [`-Wextra-tokens`] information in
the diagnostic. This information tells you the flag needed to enable
or disable the diagnostic, either from the command line or through
`#pragma GCC diagnostic`.

**`-fdiagnostics-show-category=none/id/name`**

Enable printing category information in diagnostic line.

This option, which defaults to "none", controls whether or not Clang
prints the category associated with a diagnostic when emitting it.
Each diagnostic may or may not have an associated category, if it
has one, it is listed in the diagnostic categorization field of the
diagnostic line (in the []'s).

For example, a format string warning will produce these three
renditions based on the setting of this option:

```
t.c:3:11: warning: conversion specifies type 'char *' but the argument has type 'int' [-Wformat]
t.c:3:11: warning: conversion specifies type 'char *' but the argument has type 'int' [-Wformat,1]
t.c:3:11: warning: conversion specifies type 'char *' but the argument has type 'int' [-Wformat,Format String]
```

This category can be used by clients that want to group diagnostics
by category, so it should be a high-level category. We want dozens
of these, not hundreds or thousands of them.

**`-f[no-]save-optimization-record[=<format>]`**

Enable optimization remarks during compilation and write them to a separate
file.

This option, which defaults to off, controls whether Clang writes
optimization reports to a separate file. By recording diagnostics in a file,
users can parse or sort the remarks in a convenient way.

By default, the serialization format is YAML.

The supported serialization formats are:

- (opt_fsave_optimization_record_yaml)=
  `-fsave-optimization-record=yaml`: A structured YAML format.

- (opt_fsave_optimization_record_bitstream)=
  `-fsave-optimization-record=bitstream`: A binary format based on LLVM
  Bitstream.

The output file is controlled by `-foptimization-record-file`.

In the absence of an explicit output file, the file is chosen using the
following scheme:

`<base>.opt.<format>`

where `<base>` is based on the output file of the compilation (whether
it's explicitly specified through `-o` or not) when used with `-c` or `-S`.
For example:

* `clang -fsave-optimization-record -c in.c -o out.o` will generate
  `out.opt.yaml`

* `clang -fsave-optimization-record -c in.c` will generate
  `in.opt.yaml`

When targeting (Thin)LTO, the base is derived from the output filename, and
the extension is not dropped.

When targeting ThinLTO, the following scheme is used:

`<base>.opt.<format>.thin.<num>.<format>`

Darwin-only: when used for generating a linked binary from a source file
(through an intermediate object file), the driver will invoke `cc1` to
generate a temporary object file. The temporary remark file will be emitted
next to the object file, which will then be picked up by `dsymutil` and
emitted in the .dSYM bundle. This is available for all formats except YAML.

For example:

`clang -fsave-optimization-record=bitstream in.c -o out` will generate

* `/var/folders/43/9y164hh52tv_2nrdxrj31nyw0000gn/T/a-9be59b.o`

* `/var/folders/43/9y164hh52tv_2nrdxrj31nyw0000gn/T/a-9be59b.opt.bitstream`

* `out`

* `out.dSYM/Contents/Resources/Remarks/out`

Darwin-only: compiling for multiple architectures will use the following
scheme:

`<base>-<arch>.opt.<format>`

Note that this is incompatible with passing the
`-foptimization-record-file` option.

**`-foptimization-record-file`**

Control the file to which optimization reports are written. This implies
`-fsave-optimization-record`.

 On Darwin platforms, this is incompatible with passing multiple
 `-arch <arch>` options.

**`-foptimization-record-passes`**

Only include passes which match a specified regular expression.

When optimization reports are being output (see
`-fsave-optimization-record`), this
option controls the passes that will be included in the final report.

If this option is not used, all the passes are included in the optimization
record.

**`-f[no-]diagnostics-show-hotness`**

Enable profile hotness information in diagnostic line.

This option controls whether Clang prints the profile hotness associated
with diagnostics in the presence of profile-guided optimization information.
This is currently supported with optimization remarks (see
`Options to Emit Optimization Reports`). The hotness information
allows users to focus on the hot optimization remarks that are likely to be
more relevant for run-time performance.

For example, in this output, the block containing the callsite of `foo` was
executed 3000 times according to the profile data:

```
s.c:7:10: remark: foo inlined into bar (hotness: 3000) [-Rpass-analysis=inline]
  sum += foo(x, x - 2);
         ^
```

This option is implied when
`-fsave-optimization-record` is used.
Otherwise, it defaults to off.

**`-fdiagnostics-hotness-threshold`**

Prevent optimization remarks from being output if they do not have at least
this hotness value.

This option, which defaults to zero, controls the minimum hotness an
optimization remark would need in order to be output by Clang. This is
currently supported with optimization remarks (see `Options to Emit
Optimization Reports`) when profile hotness information in
diagnostics is enabled (see
`-fdiagnostics-show-hotness`).

**`-f[no-]diagnostics-fixit-info`**

Enable "FixIt" information in the diagnostics output.

This option, which defaults to on, controls whether or not Clang
prints the information on how to fix a specific diagnostic
underneath it when it knows. For example, in this output:

```
test.c:28:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
       //
```

Passing **-fno-diagnostics-fixit-info** will prevent Clang from
printing the "//" line at the end of the message. This information
is useful for users who may not understand what is wrong, but can be
confusing for machine parsing.

**`-fdiagnostics-print-source-range-info`**

Print machine parsable information about source ranges.
This option makes Clang print information about source ranges in a machine
parsable format after the file/line/column number information. The
information is a simple sequence of brace enclosed ranges, where each range
lists the start and end line/column locations. For example, in this output:

```
exprs.c:47:15:{47:8-47:14}{47:17-47:24}: error: invalid operands to binary expression ('int *' and '_Complex float')
   P = (P-42) + Gamma*4;
       ~~~~~~ ^ ~~~~~~~
```

The {}'s are generated by -fdiagnostics-print-source-range-info.

The printed column numbers count bytes from the beginning of the
line; take care if your source contains multibyte characters.

**`-fdiagnostics-parseable-fixits`**

Print Fix-Its in a machine parseable form.

This option makes Clang print available Fix-Its in a machine
parseable format at the end of diagnostics. The following example
illustrates the format:

```
fix-it:"t.cpp":{7:25-7:29}:"Gamma"
```

The range printed is a half-open range, so in this example the
characters at column 25 up to but not including column 29 on line 7
in t.cpp should be replaced with the string "Gamma". Either the
range or the replacement string may be empty (representing strict
insertions and strict erasures, respectively). Both the file name
and the insertion string escape backslash (as "\\\\"), tabs (as
"\\t"), newlines (as "\\n"), double quotes(as "\\"") and
non-printable characters (as octal "\\xxx").

The printed column numbers count bytes from the beginning of the
line; take care if your source contains multibyte characters.

**`-fno-elide-type`**

Turns off elision in template type printing.

The default for template type printing is to elide as many template
arguments as possible, removing those which are the same in both
template types, leaving only the differences. Adding this flag will
print all the template arguments. If supported by the terminal,
highlighting will still appear on differing arguments.

Default:

```
t.cc:4:5: note: candidate function not viable: no known conversion from 'vector<map<[...], map<float, [...]>>>' to 'vector<map<[...], map<double, [...]>>>' for 1st argument;
```

-fno-elide-type:

```
t.cc:4:5: note: candidate function not viable: no known conversion from 'vector<map<int, map<float, int>>>' to 'vector<map<int, map<double, int>>>' for 1st argument;
```

**`-fdiagnostics-show-template-tree`**

Template type diffing prints a text tree.

For diffing large templated types, this option will cause Clang to
display the templates as an indented text tree, one argument per
line, with differences marked inline. This is compatible with
-fno-elide-type.

Default:

```
t.cc:4:5: note: candidate function not viable: no known conversion from 'vector<map<[...], map<float, [...]>>>' to 'vector<map<[...], map<double, [...]>>>' for 1st argument;
```

With `-fdiagnostics-show-template-tree`:

```
t.cc:4:5: note: candidate function not viable: no known conversion for 1st argument;
  vector<
    map<
      [...],
      map<
        [float != double],
        [...]>>>
```

**`-fcaret-diagnostics-max-lines:`**

Controls how many lines of code clang prints for diagnostics. By default,
clang prints a maximum of 16 lines of code.

**`-fdiagnostics-show-line-numbers:`**

Controls whether clang will print a margin containing the line number on
the left of each line of code it prints for diagnostics.

Default:

```
test.cpp:5:1: error: 'main' must return 'int'
    5 | void main() {}
      | ^~~~
      | int
```

With -fno-diagnostics-show-line-numbers:

```
test.cpp:5:1: error: 'main' must return 'int'
void main() {}
^~~~
int
```

#### Individual Warning Groups

TODO: Generate this from tblgen. Define one anchor per warning group.

**`-Wextra-tokens`**

Warn about excess tokens at the end of a preprocessor directive.

This option, which defaults to on, enables warnings about extra
tokens at the end of preprocessor directives. For example:

```
test.c:28:8: warning: extra tokens at end of #endif directive [-Wextra-tokens]
#endif bad
       ^
```

These extra tokens are not strictly conforming, and are usually best
handled by commenting them out.

**`-Wambiguous-member-template`**

Warn about unqualified uses of a member template whose name resolves to
another template at the location of the use.

This option, which defaults to on, enables a warning in the
following code:

```
template<typename T> struct set{};
template<typename T> struct trait { typedef const T& type; };
struct Value {
  template<typename T> void set(typename trait<T>::type value) {}
};
void foo() {
  Value v;
  v.set<double>(3.2);
}
```

C++ [basic.lookup.classref] requires this to be an error, but,
because it's hard to work around, Clang downgrades it to a warning
as an extension.

**`-Wbind-to-temporary-copy`**

Warn about an unusable copy constructor when binding a reference to a
temporary.

This option enables warnings about binding a
reference to a temporary when the temporary doesn't have a usable
copy constructor. For example:

```cpp
struct NonCopyable {
  NonCopyable();
private:
  NonCopyable(const NonCopyable&);
};
void foo(const NonCopyable&);
void bar() {
  foo(NonCopyable());  // Disallowed in C++98; allowed in C++11.
}
```

```cpp
struct NonCopyable2 {
  NonCopyable2();
  NonCopyable2(NonCopyable2&);
};
void foo(const NonCopyable2&);
void bar() {
  foo(NonCopyable2());  // Disallowed in C++98; allowed in C++11.
}
```

Note that if `NonCopyable2::NonCopyable2()` has a default argument
whose instantiation produces a compile error, that error will still
be a hard error in C++98 mode even if this warning is turned off.

### Options to Control Clang Crash Diagnostics

As unbelievable as it may sound, Clang does crash from time to time.
Generally, this only occurs to those living on the [bleeding
edge](https://llvm.org/releases/download.html#svn). Clang goes to great
lengths to assist you in filing a bug report. Specifically, Clang
generates preprocessed source file(s) and associated run script(s) upon
a crash. These files should be attached to a bug report to ease
reproducibility of the failure. Below are the command line options to
control the crash diagnostics.

**`-fcrash-diagnostics=<val>`**

Valid values are:

* `off` (Disable auto-generation of preprocessed source files during a clang crash.)
* `compiler` (Generate diagnostics for compiler crashes (default))
* `all` (Generate diagnostics for all tools which support it)

**`-fno-crash-diagnostics`**

Disable auto-generation of preprocessed source files during a clang crash.

The `-fno-crash-diagnostics` flag can be helpful for speeding the process
of generating a delta reduced test case.

**`-fcrash-diagnostics-dir=<dir>`**

Specify where to write the crash diagnostics files; defaults to the
usual location for temporary files.

**`CLANG_CRASH_DIAGNOSTICS_DIR=<dir>`**

Like `-fcrash-diagnostics-dir=<dir>`, specifies where to write the
crash diagnostics files, but with lower precedence than the option.

**`-fcrash-diagnostics-tar=<path>`**

Specify where to write the crash diagnostics files as a tarball.

Clang is also capable of generating preprocessed source file(s) and associated
run script(s) even without a crash. This is especially useful when trying to
generate a reproducer for warnings or errors while using modules.

**`-gen-reproducer`**

Generates preprocessed source files, a reproducer script and if relevant, a
cache containing: built module pcm's and all headers needed to rebuild the
same modules.

### Options to Emit Optimization Reports

Optimization reports trace, at a high-level, all the major decisions
made by compiler transformations. For instance, when the inliner
decides to inline function `foo()` into `bar()`, or the loop unroller
decides to unroll a loop N times, or the vectorizer decides to
vectorize a loop body.

Clang offers a family of flags which the optimizers can use to emit
a diagnostic in three cases:

1. When the pass makes a transformation (`-Rpass`).
2. When the pass fails to make a transformation (`-Rpass-missed`).
3. When the pass determines whether or not to make a transformation
   (`-Rpass-analysis`).

NOTE: Although the discussion below focuses on `-Rpass`, the exact
same options apply to `-Rpass-missed` and `-Rpass-analysis`.

Since there are dozens of passes inside the compiler, each of these flags
take a regular expression that identifies the name of the pass which should
emit the associated diagnostic. For example, to get a report from the inliner,
compile the code with:

```console
$ clang -O2 -Rpass=inline code.cc -o code
code.cc:4:25: remark: foo inlined into bar [-Rpass=inline]
int bar(int j) { return foo(j, j - 2); }
                        ^
```

Note that remarks from the inliner are identified with `[-Rpass=inline]`.
To request a report from every optimization pass, you should use
`-Rpass=.*` (in fact, you can use any valid POSIX regular
expression). However, do not expect a report from every transformation
made by the compiler. Optimization remarks do not really make sense
outside of the major transformations (e.g., inlining, vectorization,
loop optimizations) and not every optimization pass supports this
feature.

Note that when using profile-guided optimization information, profile hotness
information can be included in the remarks (see
`-fdiagnostics-show-hotness`).

#### Current limitations

1. Optimization remarks that refer to function names will display the
   mangled name of the function. Since these remarks are emitted by the
   back end of the compiler, it does not know anything about the input
   language, nor its mangling rules.
2. Some source locations are not displayed correctly. The front end has
   a more detailed source location tracking than the locations included
   in the debug info (e.g., the front end can locate code inside macro
   expansions). However, the locations used by `-Rpass` are
   translated from debug annotations. That translation can be lossy,
   which results in some remarks having no location information.

### Options to Emit Resource Consumption Reports

These are options that report execution time and consumed memory of different
compilations steps.

**`-ftime-trace[=<path>]`**

Write a Chrome tracing-format JSON time trace for the compilation.
Without a path, Clang derives the JSON filename from the compilation output.
A path names the JSON file or a directory that will contain it.

```console
$ clang -c foo.c -ftime-trace=compile-trace.json -o foo.o
```

**`-ftime-trace-granularity`**

Sets the minimum recorded duration in microseconds (500 by default).

**`-ftime-trace-verbose`**

Records additional event details, including source filenames, and can increase
the trace size by two to three times.

**`-fproc-stat-report=`**

This option requests the driver to print used memory and execution time of each
compilation step. The `clang` driver during execution calls different tools,
like compiler, assembler, linker etc. With this option the driver reports
total execution time, the execution time spent in user mode and peak memory
usage of each called tool. Value of the option specifies where the report
is sent to. If it specifies a regular file, the data are saved to this file in
CSV format:

```console
$ clang -fproc-stat-report=abc foo.c
$ cat abc
clang-11,"/tmp/foo-123456.o",92000,84000,87536
ld,"a.out",900,8000,53568
```

The data on each row represent:

* file name of the tool executable,
* output file name in quotes,
* total execution time in microseconds,
* execution time in user mode in microseconds,
* peak memory usage in Kb.

It is possible to specify this option without any value. In this case statistics
are printed on standard output in human-readable format:

```console
$ clang -fproc-stat-report foo.c
clang-11: output=/tmp/foo-855a8e.o, total=68.000 ms, user=60.000 ms, mem=86920 Kb
ld: output=a.out, total=8.000 ms, user=4.000 ms, mem=52320 Kb
```

The report file specified in the option is locked for write, so this option
can be used to collect statistics in parallel builds. The report file is not
cleared, new data is appended to it, thus making possible to accumulate build
statistics.

You can also use environment variables to control the process statistics reporting.
Setting `CC_PRINT_PROC_STAT` to `1` enables the feature, the report goes to
stdout in human-readable format.
Setting `CC_PRINT_PROC_STAT_FILE` to a fully qualified file path makes it report
process statistics to the given file in the CSV format. Specifying a relative
path will likely lead to multiple files with the same name created in different
directories, since the path is relative to a changing working directory.

These environment variables are handy when you need to request the statistics
report without changing your build scripts or alter the existing set of compiler
options. Note that `-fproc-stat-report` takes precedence over `CC_PRINT_PROC_STAT`
and `CC_PRINT_PROC_STAT_FILE`.

```console
$ export CC_PRINT_PROC_STAT=1
$ export CC_PRINT_PROC_STAT_FILE=~/project-build-proc-stat.csv
$ make
```

### Other Options

Clang options that don't fit neatly into other categories.

**`-fgnuc-version=`**

This flag controls the value of `__GNUC__` and related macros. This flag
does not enable or disable any GCC extensions implemented in Clang. Setting
the version to zero causes Clang to leave `__GNUC__` and other GNU-namespaced
macros, such as `__GXX_WEAK__`, undefined.

**`-MV`**

When emitting a dependency file, use formatting conventions appropriate
for NMake or Jom. Ignored unless another option causes Clang to emit a
dependency file.

When Clang emits a dependency file (e.g., you supplied the -M option)
most filenames can be written to the file without any special formatting.
Different Make tools will treat different sets of characters as "special"
and use different conventions for telling the Make tool that the character
is actually part of the filename. Normally, Clang uses backslash to "escape"
a special character, which is the convention used by GNU Make. The -MV
option tells Clang to put double-quotes around the entire filename, which
is the convention used by NMake and Jom.

**`-femit-dwarf-unwind=<value>`**

When to emit DWARF unwind (EH frame) info. This is a Mach-O-specific option.

Valid values are:

* `no-compact-unwind` - Only emit DWARF unwind when compact unwind encodings
 aren't available. This is the default for arm64.
* `always` - Always emit DWARF unwind regardless.
* `dwarf-only` - Always emit DWARF unwind, and force compact unwind to defer
 to DWARF.
* `default` - Use the platform-specific default (`always` for all
 non-arm64-platforms).

`no-compact-unwind` is a performance optimization -- Clang will emit smaller
object files that are more quickly processed by the linker. This may cause
binary compatibility issues on older x86_64 targets, however, so use it with
caution.

**`-fdisable-block-signature-string`**

Instruct clang not to emit the signature string for blocks. Disabling the
string can potentially break existing code that relies on it. Users should
carefully consider this possibility when using the flag.

### Configuration files

Configuration files group command-line options and allow all of them to be
specified just by referencing the configuration file. They may be used, for
example, to collect options required to tune compilation for a particular
target, such as `-L`, `-I`, `-l`, `--sysroot`, codegen options, etc.

Configuration files can be either specified on the command line or loaded
from default locations. If both variants are present, the default configuration
files are loaded first.

The command line option `--config=` can be used to specify explicit
configuration files in a Clang invocation. If the option is used multiple times,
all specified files are loaded, in order. For example:

```
clang --config=/home/user/cfgs/testing.txt
clang --config=debug.cfg --config=runtimes.cfg
```

If the provided argument contains a directory separator, it is considered as
a file path, and options are read from that file. Otherwise the argument is
treated as a file name and is searched for sequentially in the directories:

- user directory,
- system directory,
- the directory where Clang executable resides.

Both user and system directories for configuration files can be specified
either during build or during runtime. At build time, use
`CLANG_CONFIG_FILE_USER_DIR` and `CLANG_CONFIG_FILE_SYSTEM_DIR`. At run
time use the `--config-user-dir=` and `--config-system-dir=` command line
options. Specifying config directories at runtime overrides the config
directories set at build time. The first file found is used. It is an error if
the required file cannot be found.

The default configuration files are searched for in the same directories
following the rules described in the next paragraphs. Loading default
configuration files can be disabled entirely via passing
the `--no-default-config` flag.

First, the algorithm searches for a configuration file named
`<triple>-<driver>.cfg` where `triple` is the triple for the target being
built, and `driver` is the name of the currently used driver. The algorithm
first attempts to use the canonical name for the driver used, then falls back
to the one found in the executable name.

The following canonical driver names are used:

- `clang` for the `gcc` driver (used to compile C programs)
- `clang++` for the `gxx` driver (used to compile C++ programs)
- `clang-cpp` for the `cpp` driver (pure preprocessor)
- `clang-cl` for the `cl` driver
- `flang` for the `flang` driver
- `clang-dxc` for the `dxc` driver

For example, when calling `x86_64-pc-linux-gnu-clang-g++`,
the driver will first attempt to use the configuration file named:

```
x86_64-pc-linux-gnu-clang++.cfg
```

If this file is not found, it will attempt to use the name found
in the executable instead:

```
x86_64-pc-linux-gnu-clang-g++.cfg
```

Note that options such as `--driver-mode=`, `--target=`, `-m32` affect
the search algorithm. For example, the aforementioned executable called with
`-m32` argument will instead search for:

```
i386-pc-linux-gnu-clang++.cfg
```

If none of the aforementioned files are found, the driver will instead search
for separate driver and target configuration files and attempt to load both.
The former is named `<driver>.cfg` while the latter is named
`<triple>.cfg`. Similarly to the previous variants, the canonical driver name
will be preferred, and the compiler will fall back to the actual name.

For example, `x86_64-pc-linux-gnu-clang-g++` will attempt to load two
configuration files named respectively:

```
clang++.cfg
x86_64-pc-linux-gnu.cfg
```

with fallback to trying:

```
clang-g++.cfg
x86_64-pc-linux-gnu.cfg
```

It is not an error if either of these files is not found.

The configuration file consists of command-line options specified on one or more
lines. Lines composed of whitespace characters only are ignored as well as lines
in which the first non-blank character is `#`. A `#` elsewhere on a line also
starts a comment that runs to the end of the line, as long as it begins a new
word (i.e. is preceded by whitespace) and is not inside a quoted string. Long
options may be split between several lines by a trailing backslash.

Here is an example of a configuration file:

```
# Several options on line
-c --target=x86_64-unknown-linux-gnu

# Long option split between lines
-I/usr/lib/gcc/x86_64-linux-gnu/5.4.0/../../../../\
include/c++/5.4.0

# other config files may be included
@linux.options

-Wall # trailing comments are supported
```

Files included by `@file` directives in configuration files are resolved
relative to the including file. For example, if a configuration file
`~/.llvm/target.cfg` contains the directive `@os/linux.opts`, the file
`linux.opts` is searched for in the directory `~/.llvm/os`. Another way to
include a file content is using the command line option `--config=`. It works
similarly but the included file is searched for using the rules for configuration
files.

To generate paths relative to the configuration file, the `<CFGDIR>` token may
be used. This will expand to the absolute path of the directory containing the
configuration file.

In cases where a configuration file is deployed alongside SDK contents, the
SDK directory can remain fully portable by using `<CFGDIR>` prefixed paths.
In this way, the user may only need to specify a root configuration file with
`--config=` to establish every aspect of the SDK with the compiler:

```
--target=foo
-isystem <CFGDIR>/include
-L <CFGDIR>/lib
-T <CFGDIR>/ldscripts/link.ld
```

Usually, config file options are placed before command-line options, regardless
of the actual operation to be performed. The exception is being made for the
options prefixed with the `$` character. These will be used only when the linker
is being invoked, and added after all of the command-line specified linker
inputs. Here is an example of `$`-prefixed options:

```
$-Wl,-Bstatic $-lm
$-Wl,-Bshared
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
