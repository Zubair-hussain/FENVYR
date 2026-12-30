# Using Python on Windows: Additional modules

Even though Python aims to be portable among all platforms, there are features
that are unique to Windows.  A couple of modules, both in the standard library
and external, and snippets exist to use these features.

The Windows-specific standard modules are documented in
`mswin-specific-services`.

### PyWin32

The `PyWin32` module by Mark Hammond
is a collection of modules for advanced Windows-specific support.  This includes
utilities for:

* [Component Object Model](https://learn.microsoft.com/windows/win32/com/component-object-model--com--portal)
  (COM)
* Win32 API calls
* Registry
* Event log
* [Microsoft Foundation Classes](https://learn.microsoft.com/cpp/mfc/mfc-desktop-applications)
  (MFC) user interfaces

[PythonWin](https://web.archive.org/web/20060524042422/
https://www.python.org/windows/pythonwin/) is a sample MFC application
shipped with PyWin32.  It is an embeddable IDE with a built-in debugger.

**See also:**

   [Win32 How Do I...?](https://timgolden.me.uk/python/win32_how_do_i.html)
      by Tim Golden

   [Python and COM](https://www.boddie.org.uk/python/COM.html)
      by David and Paul Boddie

### cx_Freeze

[cx_Freeze](https://cx-freeze.readthedocs.io/en/latest/)
wraps Python scripts into executable Windows programs
(`{*}.exe` files).  When you have done this, you can distribute your
application without requiring your users to install Python.

---
Source: Python documentation, https://docs.python.org/3/using/windows.html. Licence: PSF License 2, examples 0BSD.
