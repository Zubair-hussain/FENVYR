# tkinter --- Python interface to Tcl/Tk

**`tkinter`**

**Source code:** `Lib/tkinter/__init__.py`

--------------

The `tkinter` package ("Tk interface") is the standard Python interface to
the Tcl/Tk GUI toolkit.  Both Tk and `tkinter` are available on most Unix
platforms, including macOS, as well as on Windows systems.

Running `python -m tkinter` from the command line should open a window
demonstrating a simple Tk interface, letting you know that `tkinter` is
properly installed on your system, and also showing what version of Tcl/Tk is
installed, so you can read the Tcl/Tk documentation specific to that version.

Tkinter supports a range of Tcl/Tk versions, which must be built with
thread support.
Tcl/Tk 8.5.12 is the minimum supported version; the official Python binary
release bundles Tcl/Tk 9.0.
See the source code for the `_tkinter` module for more information about
supported versions.

Changed in version 3.11
   Support for Tcl/Tk versions older than 8.5.12 was removed.

Changed in version 3.16
   Support for Tcl/Tk built without thread support was removed.

Tkinter is not a thin wrapper, but adds a fair amount of its own logic to
make the experience more pythonic. This documentation will concentrate on these
additions and changes, and refer to the official Tcl/Tk documentation for
details that are unchanged.

**Note:**

   Tcl/Tk 8.5 (2007) introduced a modern set of themed user interface components
   along with a new API to use them (see `tkinter.ttk`).
   Both old and new APIs are still available.
   Most documentation you will find online still uses the old API and
   can be woefully outdated.

**See also:**

   * [TkDocs](https://tkdocs.com/)
      Extensive tutorial on creating user interfaces with Tkinter.  Explains key concepts,
      and illustrates recommended approaches using the modern API.

   * [Tkinter 8.5 reference: a GUI for Python](https://www.tkdocs.com/shipman/)
      Reference documentation for Tkinter 8.5 detailing available classes, methods, and options.

   Tcl/Tk Resources:

   * [Tk commands](https://www.tcl-lang.org/man/tcl9.0/TkCmd/index.html)
      Comprehensive reference to each of the underlying Tcl/Tk commands used by Tkinter.

   * [Tcl/Tk Home Page](https://www.tcl.tk)
      Additional documentation, and links to Tcl/Tk core development.

   Books:

   * [Modern Tkinter for Busy Python Developers](https://tkdocs.com/book.html)
      By Mark Roseman. (ISBN 978-1999149567)

   * [Python GUI programming with Tkinter](https://www.packtpub.com/en-us/product/python-gui-programming-with-tkinter-9781788835886)
      By Alan D. Moore. (ISBN 978-1788835886)

   * [Programming Python](https://learning-python.com/about-pp4e.html)
      By Mark Lutz; has excellent coverage of Tkinter. (ISBN 978-0596158101)

   * [Tcl and the Tk Toolkit (2nd edition)](https://www.amazon.com/exec/obidos/ASIN/032133633X)
      By John Ousterhout, inventor of Tcl/Tk, and Ken Jones; does not cover Tkinter. (ISBN 978-0321336330)

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.html. Licence: PSF License 2, examples 0BSD.
