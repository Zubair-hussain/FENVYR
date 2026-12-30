# sysconfig --- Provide access to Python's configuration information: Prefix scheme

The "prefix scheme" is useful when you wish to use one Python installation to
perform the build/install (i.e., to run the setup script), but install modules
into the third-party module directory of a different Python installation (or
something that looks like a different Python installation).  If this sounds a
trifle unusual, it is---that's why the user and home schemes come before.  However,
there are at least two known cases where the prefix scheme will be useful.

First, consider that many Linux distributions put Python in `/usr`, rather
than the more traditional `/usr/local`.  This is entirely appropriate,
since in those cases Python is part of "the system" rather than a local add-on.
However, if you are installing Python modules from source, you probably want
them to go in `/usr/local/lib/python2.{X}` rather than
`/usr/lib/python2.{X}`.

Another possibility is a network filesystem where the name used to write to a
remote directory is different from the name used to read it: for example, the
Python interpreter accessed as `/usr/local/bin/python` might search for
modules in `/usr/local/lib/python2.{X}`, but those modules would have to
be installed to, say, `/mnt/{@server}/export/lib/python2.{X}`.

### `posix_prefix`

============== ==========================================================
Path           Installation directory
============== ==========================================================
*stdlib*       `{prefix}/lib/python{X.Y}`
*platstdlib*   `{prefix}/lib/python{X.Y}`
*platlib*      `{prefix}/lib/python{X.Y}/site-packages`
*purelib*      `{prefix}/lib/python{X.Y}/site-packages`
*include*      `{prefix}/include/python{X.Y}`
*platinclude*  `{prefix}/include/python{X.Y}`
*scripts*      `{prefix}/bin`
*data*         `{prefix}`
============== ==========================================================

### `nt`

============== ==========================================================
Path           Installation directory
============== ==========================================================
*stdlib*       `{prefix}\\Lib`
*platstdlib*   `{prefix}\\Lib`
*platlib*      `{prefix}\\Lib\\site-packages`
*purelib*      `{prefix}\\Lib\\site-packages`
*include*      `{prefix}\\Include`
*platinclude*  `{prefix}\\Include`
*scripts*      `{prefix}\\Scripts`
*data*         `{prefix}`
============== ==========================================================

---
Source: Python documentation, https://docs.python.org/3/library/sysconfig.html. Licence: PSF License 2, examples 0BSD.
