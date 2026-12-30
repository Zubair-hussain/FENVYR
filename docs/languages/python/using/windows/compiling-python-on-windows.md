# Using Python on Windows: Compiling Python on Windows

If you want to compile CPython yourself, first thing you should do is get the
[source](https://www.python.org/downloads/source/). You can download either the
latest release's source or just grab a fresh [checkout](https://devguide.python.org/setup/#get-the-source-code).

The source tree contains a build solution and project files for Microsoft
Visual Studio, which is the compiler used to build the official Python
releases. These files are in the `Platforms/Windows` directory.

Check `Platforms/Windows/readme.txt` for general information on the build process.

An optional ARM64EC configuration can be built with
`Platforms\Windows\build.bat -p ARM64EC` for Windows 11 on Arm. It can load ARM64EC
and compatible x64 extension modules. See `Platforms/Windows/readme.txt` for
toolchain requirements and limitations.

For extension modules, consult `building-on-windows`.

---
Source: Python documentation, https://docs.python.org/3/using/windows.html. Licence: PSF License 2, examples 0BSD.
