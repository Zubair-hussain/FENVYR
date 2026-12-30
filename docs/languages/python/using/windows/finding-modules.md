# Using Python on Windows: Finding modules

These notes supplement the description at `sys-path-init` with
detailed Windows notes.

When no `._pth` file is found, this is how `sys.path` is populated on
Windows:

* An empty entry is added at the start, which corresponds to the current
  directory.

* If the environment variable `PYTHONPATH` exists, as described in
  `using-on-envvars`, its entries are added next.  Note that on Windows,
  paths in this variable must be separated by semicolons, to distinguish them
  from the colon used in drive identifiers (such as `C:\`).

* Additional "application paths" can be added in the registry as subkeys of
  `\\SOFTWARE\\Python\\PythonCore\\{version}\\PythonPath` under both the
  `HKEY_CURRENT_USER` and `HKEY_LOCAL_MACHINE` hives.  Subkeys which have
  semicolon-delimited path strings as their default value will cause each path
  to be added to `sys.path`.  (Note that all known installers only use
  HKLM, so HKCU is typically empty.)

* If the environment variable `PYTHONHOME` is set, it is assumed as
  "Python Home".  Otherwise, the path of the main Python executable is used to
  locate a "landmark file" (either `Lib\os.py` or `pythonXY.zip`) to deduce
  the "Python Home".  If a Python home is found, the relevant sub-directories
  added to `sys.path` (such as `Lib` and `plat-win`) are based on that
  folder.  Otherwise, the core Python path is constructed from the PythonPath
  stored in the registry.

* If the Python Home cannot be located, no `PYTHONPATH` is specified in
  the environment, and no registry entries can be found, a default path with
  relative entries is used (for example, `.\Lib;.\plat-win`).

If a `pyvenv.cfg` file is found alongside the main executable or in the
directory one level above the executable, the following variations apply:

* If `home` is an absolute path and `PYTHONHOME` is not set, this
  path is used instead of the path to the main executable when deducing the
  home location.

The end result of all this is:

* When running `python.exe`, or any other .exe in the main Python
  directory (either an installed version, or directly from the PCbuild
  directory), the core path is deduced, and the core paths in the registry are
  ignored.  Other "application paths" in the registry are always read.

* When Python is hosted in another .exe (for example, in a different directory or
  embedded via COM), the "Python Home" will not be deduced, so the core path from the
  registry is used.  Other "application paths" in the registry are always read.

* If Python can't find its home and there are no registry values (frozen .exe,
  some very strange installation setup) you get a path with some default, but
  relative, paths.

For those who want to bundle Python into their application or distribution, the
following advice will prevent conflicts with other installations:

* Include a `._pth` file alongside your executable containing the
  directories to include. This will ignore paths listed in the registry and
  environment variables, and also ignore `site` unless `import site` is
  listed.

* If you are loading `python3.dll` or python_xy_dll_literal in your own
  executable, explicitly set `PyConfig.module_search_paths` before
  `Py_InitializeFromConfig`.

* Clear and/or overwrite `PYTHONPATH` and set `PYTHONHOME`
  before launching `python.exe` from your application.

* If you cannot use the previous suggestions (for example, you are a
  distribution that allows people to run `python.exe` directly), ensure
  that the landmark file (`Lib\\os.py`) exists in your install directory.
  (Note that it will not be detected inside a ZIP file, but a correctly named
  ZIP file will be detected instead.)

These will ensure that the files in a system-wide installation will not take
precedence over the copy of the standard library bundled with your application.
Otherwise, your users may experience problems using your application. Note that
the first suggestion is the best, as the others may still be susceptible to
non-standard paths in the registry and user site-packages.

Changed in version 3.6

   Add `._pth` file support and remove `applocal` option from
   `pyvenv.cfg`.

Changed in version 3.6

   Add `python{XX}.zip` as a potential landmark when directly adjacent
   to the executable.

Deprecated since version 3.6

   Modules specified in the registry under `Modules` (not `PythonPath`)
   may be imported by `importlib.machinery.WindowsRegistryFinder`.
   This finder is enabled on Windows in 3.6.0 and earlier, but may need to
   be explicitly added to `sys.meta_path` in the future.

---
Source: Python documentation, https://docs.python.org/3/using/windows.html. Licence: PSF License 2, examples 0BSD.
