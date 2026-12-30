# SanitizerCoverage: Default implementation

The sanitizer run-time (AddressSanitizer, MemorySanitizer, etc) provide a
default implementations of some of the coverage callbacks.
You may use this implementation to dump the coverage on disk at the process
exit.

Example:

```console
% cat -n cov.cc
     1  #include <stdio.h>
     2  __attribute__((noinline))
     3  void foo() { printf("foo\n"); }
     4
     5  int main(int argc, char **argv) {
     6    if (argc == 2)
     7      foo();
     8    printf("main\n");
     9  }
% clang++ -g cov.cc -fsanitize=address -fsanitize-coverage=trace-pc-guard
% ASAN_OPTIONS=coverage=1 ./a.out; wc -c *.sancov
main
SanitizerCoverage: ./a.out.7312.sancov 2 PCs written
24 a.out.7312.sancov
% ASAN_OPTIONS=coverage=1 ./a.out foo ; wc -c *.sancov
foo
main
SanitizerCoverage: ./a.out.7316.sancov 3 PCs written
24 a.out.7312.sancov
32 a.out.7316.sancov
```

Set `print_coverage_summary=0` (for example,
`ASAN_OPTIONS=coverage=1:print_coverage_summary=0`) to suppress the
`SanitizerCoverage:` summary line. Coverage files are still written.

Every time you run an executable instrumented with SanitizerCoverage
one `*.sancov` file is created during the process shutdown.
If the executable is dynamically linked against instrumented DSOs,
one `*.sancov` file will be also created for every DSO.

### Sancov data format

The format of `*.sancov` files is very simple: the first 8 bytes is the magic,
one of `0xC0BFFFFFFFFFFF64` and `0xC0BFFFFFFFFFFF32`. The last byte of the
magic defines the size of the following offsets. The rest of the data is the
offsets in the corresponding binary/DSO that were executed during the run.

### Sancov Tool

A simple `sancov` tool is provided to process coverage files.
The tool is part of LLVM project and is currently supported only on Linux.
It can handle symbolization tasks autonomously without any extra support
from the environment. You need to pass .sancov files (named
`<module_name>.<pid>.sancov` and paths to all corresponding binary elf files.
Sancov matches these files using module names and binaries file names.

```console
USAGE: sancov [options] <action> <binary files...> <.sancov files...> <.symcov files...>

Action (required):
  -covered-functions     Print all covered funcions.
  -diff                  Compute difference between two sancov files (A - B) and write to the new output sancov file
  -html-report           REMOVED. Use -symbolize & coverage-report-server.py.
  -merge                 Merges reports.
  -not-covered-functions Print all not covered funcions.
  -print-coverage-pcs    Print coverage instrumentation points addresses.
  -print-coverage-stats  Print coverage statistics.
  -print                 Print coverage addresses
  -symbolize             Produces a symbolized JSON report from binary report.
  -union                 Compute union of multiple sancov files and write to the new output sancov file

Generic Options:
  -help    Display this help
  -h       Alias for --help
  -version Display the version
  -v       Alias for --version

OPTIONS:
  -demangle=0          Alias for --no-demangle
  -demangle            Demangle function names
  -ignorelist=<string> Ignorelist file (sanitizer ignorelist format)
  -no-demangle         Do not demangle function names
  -no-skip-dead-files  List dead source files in reports
  -output=<string>     Output file for diff and union actions
  -skip-dead-files=0   Alias for --no-skip-dead-files
  -skip-dead-files     Do not list dead source files in reports
  -strip_path_prefix=<string>
                      Strip this prefix from files paths in reports
  -use_default_ignorelist=0
                      Alias for --no-use_default_ignore_list
```

### Coverage Reports

**Experimental**

`.sancov` files do not contain enough information to generate a source-level
coverage report. The missing information is contained
in debug info of the binary. Thus the `.sancov` has to be symbolized
to produce a `.symcov` file first:

```console
sancov -symbolize my_program.123.sancov my_program > my_program.123.symcov
```

The `.symcov` file can be browsed overlaid over the source code by
running `tools/sancov/coverage-report-server.py` script that will start
an HTTP server.

### Output directory

By default, .sancov files are created in the current working directory.
This can be changed with `ASAN_OPTIONS=coverage_dir=/path`:

```console
% ASAN_OPTIONS="coverage=1:coverage_dir=/tmp/cov" ./a.out foo
% ls -l /tmp/cov/*sancov
-rw-r----- 1 kcc eng 4 Nov 27 12:21 a.out.22673.sancov
-rw-r----- 1 kcc eng 8 Nov 27 12:21 a.out.22679.sancov
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
