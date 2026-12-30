# tkinter.ttk --- Tk themed widgets

**`tkinter.ttk`**

**Source code:** `Lib/tkinter/ttk.py`

--------------

The `tkinter.ttk` module provides access to the Tk themed widget set,
introduced in Tk 8.5.
Its widgets adapt their appearance to the platform's native theme,
giving an application a better and more consistent look and feel
than the classic `tkinter` widgets, whose appearance is fixed.

The basic idea for `tkinter.ttk` is to separate, to the extent possible,
the code implementing a widget's behavior from the code implementing its
appearance.

Ttk widgets are used just like the classic `tkinter` widgets
and share the same machinery:
the widget hierarchy, the geometry managers, variable coupling and event binding.
Those foundational concepts are covered in the `tkinter` documentation
and are not repeated here.

New in version 3.1

**See also:**

   [Tk Widget Styling Support (TIP #48)](https://tip.tcl-lang.org/48.html)
      The Tcl Improvement Proposal that introduced the themed widget styling engine.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.ttk.html. Licence: PSF License 2, examples 0BSD.
