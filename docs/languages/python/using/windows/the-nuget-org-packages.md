# Using Python on Windows: The nuget.org packages

New in version 3.5.2

The nuget.org package is a reduced size Python environment intended for use on
continuous integration and build systems that do not have a system-wide
install of Python. While nuget is "the package manager for .NET", it also works
perfectly fine for packages containing build-time tools.

Visit [nuget.org](https://www.nuget.org/) for the most up-to-date information
on using nuget. What follows is a summary that is sufficient for Python
developers.

The `nuget.exe` command line tool may be downloaded directly from
`https://dist.nuget.org/win-x86-commandline/latest/nuget.exe`, for example,
using curl or PowerShell. With the tool, the latest version of Python for
64-bit or 32-bit machines is installed using:

```python
nuget.exe install python -ExcludeVersion -OutputDirectory .
nuget.exe install pythonx86 -ExcludeVersion -OutputDirectory .
```

To select a particular version, add a `-Version 3.x.y`. The output directory
may be changed from `.`, and the package will be installed into a
subdirectory. By default, the subdirectory is named the same as the package,
and without the `-ExcludeVersion` option this name will include the specific
version installed. Inside the subdirectory is a `tools` directory that
contains the Python installation:

```doscon
# Without -ExcludeVersion
> .\python.3.5.2\tools\python.exe -V
Python 3.5.2

# With -ExcludeVersion
> .\python\tools\python.exe -V
Python 3.5.2
```

In general, nuget packages are not upgradeable, and newer versions should be
installed side-by-side and referenced using the full path. Alternatively,
delete the package directory manually and install it again. Many CI systems
will do this automatically if they do not preserve files between builds.

Alongside the `tools` directory is a `build\native` directory. This
contains an MSBuild properties file `python.props` that can be used in a
C++ project to reference the Python install. Including the settings will
automatically use the headers and import libraries in your build.

The package information pages on nuget.org are
[www.nuget.org/packages/python](https://www.nuget.org/packages/python)
for the 64-bit version, [www.nuget.org/packages/pythonx86](https://www.nuget.org/packages/pythonx86) for the 32-bit version, and
[www.nuget.org/packages/pythonarm64](https://www.nuget.org/packages/pythonarm64) for the ARM64 version.

Resolve error `Unable to find package 'python'` from a misconfigured `nuget.config` using:

```python
nuget.exe sources add -Name "nuget.org" -source "https://api.nuget.org/v3/index.json"
```

### Free-threaded packages

New in version 3.13

Packages containing free-threaded binaries are named
[python-freethreaded](https://www.nuget.org/packages/python-freethreaded)
for the 64-bit version, [pythonx86-freethreaded](https://www.nuget.org/packages/pythonx86-freethreaded) for the 32-bit
version, and [pythonarm64-freethreaded](https://www.nuget.org/packages/pythonarm64-freethreaded) for the ARM64
version. These packages contain both the python_x_dot_y_t_exe_literal and
`python.exe` entry points, both of which run free-threaded.

---
Source: Python documentation, https://docs.python.org/3/using/windows.html. Licence: PSF License 2, examples 0BSD.
