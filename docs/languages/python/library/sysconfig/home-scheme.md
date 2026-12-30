# sysconfig --- Provide access to Python's configuration information: Home scheme

The idea behind the "home scheme" is that you build and maintain a personal
stash of Python modules.  This scheme's name is derived from the idea of a
"home" directory on Unix, since it's not unusual for a Unix user to make their
home directory have a layout similar to `/usr/` or `/usr/local/`.
This scheme can be used by anyone, regardless of the operating system they
are installing for.

### `posix_home`

============== ===========================================================
Path           Installation directory
============== ===========================================================
*stdlib*       `{home}/lib/python`
*platstdlib*   `{home}/lib/python`
*platlib*      `{home}/lib/python`
*purelib*      `{home}/lib/python`
*include*      `{home}/include/python`
*platinclude*  `{home}/include/python`
*scripts*      `{home}/bin`
*data*         `{home}`
============== ===========================================================

---
Source: Python documentation, https://docs.python.org/3/library/sysconfig.html. Licence: PSF License 2, examples 0BSD.
