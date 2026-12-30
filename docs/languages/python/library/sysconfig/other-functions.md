# sysconfig --- Provide access to Python's configuration information: Other functions

**`get_python_version()`**

   Return the `MAJOR.MINOR` Python version number as a string.  Similar to
   `'%d.%d' % sys.version_info[:2]`.

**`get_platform()`**

   Return a string that identifies the current platform.

   This is used mainly to distinguish platform-specific build directories and
   platform-specific built distributions.  Typically includes the OS name and
   version and the architecture (as supplied by `os.uname`), although the
   exact information included depends on the OS; e.g., on Linux, the kernel
   version isn't particularly important.

   Examples of returned values:

   - linux-x86_64
   - linux-aarch64
   - solaris-2.6-sun4u

   Windows:

   - win-amd64 (64-bit Windows on AMD64, aka x86_64, Intel64, and EM64T)
   - win-arm64 (64-bit Windows on ARM64, aka AArch64)
   - win32 (all others - specifically, sys.platform is returned)

   POSIX based OS:

   - linux-x86_64
   - macosx-15.5-arm64
   - macosx-26.0-universal2 (macOS on Apple Silicon or Intel)
   - android-24-arm64_v8a

   For other non-POSIX platforms, currently just returns `sys.platform`.

**`is_python_build()`**

   Return `True` if the running Python interpreter was built from source and
   is being run from its built location, and not from a location resulting from
   e.g. running `make install` or installing via a binary installer.

**`parse_config_h(fp[, vars])`**

   Parse a `config.h`\-style file.

   *fp* is a file-like object pointing to the `config.h`\-like file.

   A dictionary containing name/value pairs is returned.  If an optional
   dictionary is passed in as the second argument, it is used instead of a new
   dictionary, and updated with the values read in the file.

**`get_config_h_filename()`**

   Return the path of `pyconfig.h`.

**`get_makefile_filename()`**

   Return the path of `Makefile`.

---
Source: Python documentation, https://docs.python.org/3/library/sysconfig.html. Licence: PSF License 2, examples 0BSD.
