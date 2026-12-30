# Using Python on Windows

This document aims to give an overview of Windows-specific behaviour you should
know about when using Python on Microsoft Windows.

Unlike most Unix systems and services, Windows does not include a system
supported installation of Python. Instead, Python can be obtained from a number
of distributors, including directly from the CPython team. Each Python
distribution will have its own benefits and drawbacks, however, consistency with
other tools you are using is generally a worthwhile benefit. Before committing
to the process described here, we recommend investigating your existing tools to
see if they can provide Python directly.

To obtain Python from the CPython team, use the Python install manager. This
is a standalone tool that makes Python available as global commands on your
Windows machine, integrates with the system, and supports updates over time. You
can download the Python install manager from python.org/downloads or through
the Microsoft Store app.

Once you have installed the Python install manager, the global `python`
command can be used from any terminal to launch your current latest version of
Python. This version may change over time as you add or remove different
versions, and the `py list` command will show which is current.

In general, we recommend that you create a `virtual environment`
for each project and run `<env>\Scripts\Activate` in your terminal to use it.
This provides isolation between projects, consistency over time, and ensures
that additional commands added by packages are also available in your session.
Create a virtual environment using `python -m venv <env path>`.

If the `python` or `py` commands do not seem to be working, see the
`Troubleshooting` section below. There are
sometimes additional manual steps required to configure your PC.

Apart from using the Python install manager, Python can also be obtained as
NuGet packages. See `windows-nuget` below for more information on these
packages.

The embeddable distros are minimal packages of Python suitable for embedding
into larger applications. They can be installed using the Python install
manager. See `windows-embeddable` below for more information on these
packages.

---
Source: Python documentation, https://docs.python.org/3/using/windows.html. Licence: PSF License 2, examples 0BSD.
