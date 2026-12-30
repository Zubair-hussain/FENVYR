# Configure Python: Python build system

### Main files of the build system

* `configure.ac` => `configure`;
* `Makefile.pre.in` => `Makefile` (created by `configure`);
* `pyconfig.h` (created by `configure`);
* `Modules/Setup`: C extensions built by the Makefile using
  `Module/makesetup` shell script;

### Main build steps

* C files (`.c`) are built as object files (`.o`).
* A static `libpython` library (`.a`) is created from objects files.
* `python.o` and the static `libpython` library are linked into the
  final `python` program.
* C extensions are built by the Makefile (see `Modules/Setup`).

### Main Makefile targets

   For the most part, when rebuilding after editing some code or
   refreshing your checkout from upstream, all you need to do is execute
   `make`, which (per Make's semantics) builds the default target, the
   first one defined in the Makefile.  By tradition (including in the
   CPython project) this is usually the `all` target. The
   `configure` script expands an `autoconf` variable,
   `@DEF_MAKE_ALL_RULE@` to describe precisely which targets ``make
   all`` will build. The choices are:

   * `profile-opt` (configured with `--enable-optimizations`)
   * `bolt-opt` (configured with `--enable-bolt`)
   * `build_emscripten` (chosen if the host platform matches
     `wasm32-emscripten`)
   * `build_wasm` (chosen if the host platform matches `wasm32-wasi*`)
   * `build_all` (configured without explicitly using any of the others)

   Depending on the most recent source file changes, Make will rebuild
   any targets (object files and executables) deemed out-of-date,
   including running `configure` again if necessary. Source/target
   dependencies are many and maintained manually however, so Make
   sometimes doesn't have all the information necessary to correctly
   detect all targets which need to be rebuilt.  Depending on which
   targets aren't rebuilt, you might experience a number of problems. If
   you have build or test problems which you can't otherwise explain,
   `make clean && make` should work around most dependency problems, at
   the expense of longer build times.

   Build the `python` program, but don't build the standard library
   extension modules. This generates a file named `platform` which
   contains a single line describing the details of the build platform,
   for example, `macosx-14.3-arm64-3.12` or `linux-x86_64-3.13`.

   Build Python using profile-guided optimization (PGO).  You can use the
   configure `--enable-optimizations` option to make this the
   default target of the `make` command (`make all` or just
   `make`).

   Remove built files.

   In addition to the work done by `make clean`, remove files
   created by the configure script.  `configure` will have to be run
   before building again. [#]_

   Build the `all` target and install Python.

   Build the `all` target and run the Python test suite with the
   `--fast-ci` option without GUI tests. Variables:

   * `TESTOPTS`: additional regrtest command-line options.
   * `TESTPYTHONOPTS`: additional Python command-line options.
   * `TESTTIMEOUT`: timeout in seconds (default: 10 minutes).

   This is similar to `make test`, but uses the `-ugui` to also run GUI tests.

   New in version 3.14

   This is similar to `make test`, but uses the `--slow-ci`
   option and default timeout of 20 minutes, instead of `--fast-ci` option.

   Regenerate (almost) all generated files. These include (but are not
   limited to) bytecode cases, and parser generator files. See
   `generated-files` for the targets that must be run separately.

### C extensions

Some C extensions are built as built-in modules, like the `sys` module.
They are built with the `Py_BUILD_CORE_BUILTIN` macro defined.
Built-in modules have no `__file__` attribute:

```python
>>> import sys
>>> sys
<module 'sys' (built-in)>
>>> sys.__file__
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
AttributeError: module 'sys' has no attribute '__file__'
```

Other C extensions are built as dynamic libraries, like the `_zoneinfo` module.
They are built with the `Py_BUILD_CORE_MODULE` macro defined.
For example on Linux x86-64:

```python
>>> import _zoneinfo
>>> _zoneinfo
<module '_zoneinfo' from '/.../lib.linux-x86_64-3.16/_zoneinfo.cpython-316d-x86_64-linux-gnu.so'>
>>> _zoneinfo.__file__
'/.../lib.linux-x86_64-3.16/_zoneinfo.cpython-316d-x86_64-linux-gnu.so'
```

`Modules/Setup` is used to generate Makefile targets to build C extensions.
At the beginning of the files, C extensions are built as built-in modules.
Extensions defined after the `*shared*` marker are built as dynamic libraries.

The `PyAPI_FUNC()`, `PyAPI_DATA()` and
`PyMODINIT_FUNC` macros of `Include/exports.h` are defined
differently depending if the `Py_BUILD_CORE_MODULE` macro is defined:

* Use `Py_EXPORTED_SYMBOL` if the `Py_BUILD_CORE_MODULE` is defined
* Use `Py_IMPORTED_SYMBOL` otherwise.

If the `Py_BUILD_CORE_BUILTIN` macro is used by mistake on a C extension
built as a shared library, its `PyInit_{xxx}()` function is not exported,
causing an `ImportError` on import.

---
Source: Python documentation, https://docs.python.org/3/using/configure.html. Licence: PSF License 2, examples 0BSD.
