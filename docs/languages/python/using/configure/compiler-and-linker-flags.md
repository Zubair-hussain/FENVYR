# Configure Python: Compiler and linker flags

Options set by the `./configure` script and environment variables and used by
`Makefile`.

### Preprocessor flags

**`CONFIGURE_CPPFLAGS`**

   Value of `CPPFLAGS` variable passed to the `./configure` script.

   New in version 3.6

**`CPPFLAGS`**

   (Objective) C/C++ preprocessor flags, e.g. `-I{include_dir}` if you have
   headers in a nonstandard directory *include_dir*.

   Both `CPPFLAGS` and `LDFLAGS` need to contain the shell's
   value to be able to build extension modules using the
   directories specified in the environment variables.

**`BASECPPFLAGS`**

   New in version 3.4

**`PY_CPPFLAGS`**

   Extra preprocessor flags added for building the interpreter object files.

   Default: `$(BASECPPFLAGS) -I. -I$(srcdir)/Include $(CONFIGURE_CPPFLAGS) $(CPPFLAGS)`.

   New in version 3.2

### Compiler flags

**`CC`**

   C compiler command.

   Example: `gcc -pthread`.

**`CXX`**

   C++ compiler command.

   Example: `g++ -pthread`.

**`CFLAGS`**

   C compiler flags.

**`CFLAGS_NODIST`**

   `CFLAGS_NODIST` is used for building the interpreter and stdlib C
   extensions.  Use it when a compiler flag should *not* be part of
   `CFLAGS` once Python is installed (`65320`).

   In particular, `CFLAGS` should not contain:

   * the compiler flag `-I` (for setting the search path for include files).
     The `-I` flags are processed from left to right, and any flags in
     `CFLAGS` would take precedence over user- and package-supplied `-I`
     flags.

   * hardening flags such as `-Werror` because distributions cannot control
     whether packages installed by users conform to such heightened
     standards.

   New in version 3.5

**`COMPILEALL_OPTS`**

   Options passed to the `compileall` command line when building PYC files
   in `make install`. Default: `-j0`.

   New in version 3.12

**`EXTRA_CFLAGS`**

   Extra C compiler flags.

**`CONFIGURE_CFLAGS`**

   Value of `CFLAGS` variable passed to the `./configure`
   script.

   New in version 3.2

**`CONFIGURE_CFLAGS_NODIST`**

   Value of `CFLAGS_NODIST` variable passed to the `./configure`
   script.

   New in version 3.5

**`BASECFLAGS`**

   Base compiler flags.

**`OPT`**

   Optimization flags.

**`CFLAGS_ALIASING`**

   Strict or non-strict aliasing flags used to compile `Python/dtoa.c`.

   New in version 3.7

**`CFLAGS_CEVAL`**

   Flags used to compile `Python/ceval.c`.

   New in version 3.14.5

**`CCSHARED`**

   Compiler flags used to build a shared library.

   For example, `-fPIC` is used on Linux and on BSD.

**`CFLAGSFORSHARED`**

   Extra C flags added for building the interpreter object files.

   Default: `$(CCSHARED)` when `--enable-shared` is used, or an empty
   string otherwise.

**`PY_CFLAGS`**

   Default: `$(BASECFLAGS) $(OPT) $(CONFIGURE_CFLAGS) $(CFLAGS) $(EXTRA_CFLAGS)`.

**`PY_CFLAGS_NODIST`**

   Default: `$(CONFIGURE_CFLAGS_NODIST) $(CFLAGS_NODIST) -I$(srcdir)/Include/internal`.

   New in version 3.5

**`PY_STDMODULE_CFLAGS`**

   C flags used for building the interpreter object files.

   Default: `$(PY_CFLAGS) $(PY_CFLAGS_NODIST) $(PY_CPPFLAGS) $(CFLAGSFORSHARED)`.

   New in version 3.7

**`PY_CORE_CFLAGS`**

   Default: `$(PY_STDMODULE_CFLAGS) -DPy_BUILD_CORE`.

   New in version 3.2

**`PY_BUILTIN_MODULE_CFLAGS`**

   Compiler flags to build a standard library extension module as a built-in
   module, like the `posix` module.

   Default: `$(PY_STDMODULE_CFLAGS) -DPy_BUILD_CORE_BUILTIN`.

   New in version 3.8

**`PURIFY`**

   Purify command. Purify is a memory debugger program.

   Default: empty string (not used).

### Linker flags

**`LINKCC`**

   Linker command used to build programs like `python` and `_testembed`.

   Default: `$(PURIFY) $(CC)`.

**`CONFIGURE_LDFLAGS`**

   Value of `LDFLAGS` variable passed to the `./configure` script.

   Avoid assigning `CFLAGS`, `LDFLAGS`, etc. so users can use
   them on the command line to append to these values without stomping the
   pre-set values.

   New in version 3.2

**`LDFLAGS_NODIST`**

   `LDFLAGS_NODIST` is used in the same manner as
   `CFLAGS_NODIST`.  Use it when a linker flag should *not* be part of
   `LDFLAGS` once Python is installed (`65320`).

   In particular, `LDFLAGS` should not contain:

   * the compiler flag `-L` (for setting the search path for libraries).
     The `-L` flags are processed from left to right, and any flags in
     `LDFLAGS` would take precedence over user- and package-supplied `-L`
     flags.

**`CONFIGURE_LDFLAGS_NODIST`**

   Value of `LDFLAGS_NODIST` variable passed to the `./configure`
   script.

   New in version 3.8

**`LDFLAGS`**

   Linker flags, e.g. `-L{lib_dir}` if you have libraries in a nonstandard
   directory *lib_dir*.

   Both `CPPFLAGS` and `LDFLAGS` need to contain the shell's
   value to be able to build extension modules using the
   directories specified in the environment variables.

   Please consider using `EXE_LDFLAGS` if the supplied linker flags are
   executable specific, e.g. GCC's `-pie` flag.

**`LIBS`**

   Linker flags to pass libraries to the linker when linking the Python
   executable.

   Example: `-lrt`.

**`LDSHARED`**

   Command to build a shared library.

   Default: `@LDSHARED@ $(PY_LDFLAGS)`.

**`BLDSHARED`**

   Command to build `libpython` shared library.

   Default: `@BLDSHARED@ $(PY_CORE_LDFLAGS)`.

**`PY_LDFLAGS`**

   Default: `$(CONFIGURE_LDFLAGS) $(LDFLAGS)`.

**`PY_LDFLAGS_NODIST`**

   Default: `$(CONFIGURE_LDFLAGS_NODIST) $(LDFLAGS_NODIST)`.

   New in version 3.8

**`PY_CORE_LDFLAGS`**

   Linker flags used for building the interpreter object files.

   New in version 3.8

**`EXE_LDFLAGS`**

   Linker flags used for building executable targets such as the
   interpreter. If supplied, `PY_CORE_EXE_LDFLAGS`
   will be used in replacement of `PY_CORE_LDFLAGS`.

   New in version 3.15

**`CONFIGURE_EXE_LDFLAGS`**

   Value of `EXE_LDFLAGS` variable passed to the `./configure`
   script.

   New in version 3.15

**`PY_CORE_EXE_LDFLAGS`**

   Linker flags used for building the interpreter and
   executable targets.

   Default: `$(PY_CORE_LDFLAGS)`

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/using/configure.html. Licence: PSF License 2, examples 0BSD.
