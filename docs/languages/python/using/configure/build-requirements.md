# Configure Python: Build requirements

To build CPython, you will need:

* A [C11](https://en.cppreference.com/w/c/11) compiler. [Optional C11
  features](https://en.wikipedia.org/wiki/C11_(C_standard_revision)#Optional_features)
  are not required.

* On Windows, Microsoft Visual Studio 2017 or later is required.

* Support for [IEEE 754](https://en.wikipedia.org/wiki/IEEE_754)
  floating-point numbers and [floating-point Not-a-Number (NaN)](https://en.wikipedia.org/wiki/NaN#Floating_point).

* Support for threads.

Changed in version 3.5
   On Windows, Visual Studio 2015 or later is now required.

Changed in version 3.6
   Selected C99 features, like `<stdint.h>` and `static inline` functions,
   are now required.

Changed in version 3.7
   Thread support is now required.

Changed in version 3.11
   C11 compiler, IEEE 754 and NaN support are now required.
   On Windows, Visual Studio 2017 or later is required.

See also `7` "Style Guide for C Code" and `11` "CPython platform
support".

### Requirements for optional modules

Some `optional modules` of the standard library
require third-party libraries installed for development
(for example, header files must be available).

Missing requirements are reported in the `configure` output.
Modules that are missing due to missing dependencies are listed near the end
of the `make` output,
sometimes using an internal name, for example, `_ctypes` for `ctypes`
module.

If you distribute a CPython interpreter without optional modules,
it's best practice to advise users, who generally expect that
standard library modules are available.

Dependencies to build optional modules are:

   :align: left

   * - Dependency
     - Minimum version
     - Python module
   * - [libbz2](https://sourceware.org/bzip2/) or
       [libbzip2-rs](https://github.com/trifectatechfoundation/libbzip2-rs) [1]_
     -
     - `bz2`
   * - [libffi](https://sourceware.org/libffi/)
     - 3.3.0 recommended
     - `ctypes`
   * - [liblzma](https://tukaani.org/xz/)
     -
     - `lzma`
   * - [libmpdec](https://www.bytereef.org/mpdecimal/doc/libmpdec/)
     - 2.5.0
     - `decimal` [2]_
   * - [libreadline](https://tiswww.case.edu/php/chet/readline/rltop.html) or
       [libedit](https://www.thrysoee.dk/editline/) [3]_
     -
     - `readline`
   * - [libuuid](https://linux.die.net/man/3/libuuid)
     -
     - `_uuid` [4]_
   * - [ncurses](https://gnu.org/software/ncurses/ncurses.html) [5]_
     -
     - `curses`
   * - [OpenSSL](https://openssl-library.org/)
     - [8]_
     - `ssl`, `hashlib` [6]_
   * - [SQLite](https://sqlite.org/)
     - 3.15.2
     - `sqlite3`
   * - [Tcl/Tk](https://www.tcl-lang.org/)
     - 8.5.12
     - `tkinter`, `IDLE`, `turtle`
   * - [zlib](https://www.zlib.net),
       [zlib-ng](https://github.com/zlib-ng/zlib-ng), or
       [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs/) [7]_
     - | 1.2.2.1 (zlib, zlib-ng)
       | 0.6.0 (zlib-rs)
     - `zlib`, `gzip`, `ensurepip`
   * - [zstd](https://facebook.github.io/zstd/)
     - 1.4.5
     - `compression.zstd`

Note that the table does not include all optional modules; in particular,
platform-specific modules like `winreg` are not listed here.

**See also:**

   * The [devguide](https://devguide.python.org/getting-started/setup-building/#install-dependencies)
     includes a full list of dependencies required to build all modules and
     instructions on how to install them on common platforms.
   * `--with-system-expat` allows building with an external
     [libexpat](https://libexpat.github.io/) library.
   * `configure-options-for-dependencies`

Changed in version 3.1
   Tcl/Tk version 8.3.1 is now required for `tkinter`.

Changed in version 3.5
   Tcl/Tk version 8.4 is now required for `tkinter`.

Changed in version 3.7
   OpenSSL 1.0.2 is now required for `hashlib` and `ssl`.

Changed in version 3.10
   OpenSSL 1.1.1 is now required for `hashlib` and `ssl`.
   SQLite 3.7.15 is now required for `sqlite3`.

Changed in version 3.11
   Tcl/Tk version 8.5.12 is now required for `tkinter`.

Changed in version 3.13
   SQLite 3.15.2 is now required for `sqlite3`.

---
Source: Python documentation, https://docs.python.org/3/using/configure.html. Licence: PSF License 2, examples 0BSD.
