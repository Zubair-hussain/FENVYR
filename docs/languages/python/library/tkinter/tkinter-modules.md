# tkinter --- Python interface to Tcl/Tk: Tkinter modules

Support for Tkinter is spread across several modules. Most applications will need the
main `tkinter` module, as well as the `tkinter.ttk` module, which provides
the modern themed widget set and API:

```python
from tkinter import *
from tkinter import ttk
```

The modules that provide Tk support include:

`tkinter`
   Main Tkinter module.

`tkinter.colorchooser`
   Dialog to let the user choose a color.

`tkinter.commondialog`
   Base class for the dialogs defined in the other modules listed here.

`tkinter.filedialog`
   Common dialogs to allow the user to specify a file to open or save.

`tkinter.font`
   Utilities to help work with fonts.

`tkinter.fontchooser`
   Dialog to let the user choose a font.

`tkinter.messagebox`
   Access to standard Tk dialog boxes.

`tkinter.scrolledtext`
   Text widget with a vertical scroll bar built in.

`tkinter.simpledialog`
   Basic dialogs and convenience functions.

`tkinter.systray`
   System tray icon and desktop notifications.

`tkinter.ttk`
   Themed widget set introduced in Tk 8.5, providing modern alternatives
   for many of the classic widgets in the main `tkinter` module.

Additional modules:

**`_tkinter`**

`_tkinter`
   A binary module that contains the low-level interface to Tcl/Tk.
   It is automatically imported by the main `tkinter` module,
   and should never be used directly by application programmers.
   It is usually a shared library (or DLL), but might in some cases be
   statically linked with the Python interpreter.

`idlelib`
   Python's Integrated Development and Learning Environment (IDLE). Based
   on `tkinter`.

`tkinter.constants`
   Symbolic constants that can be used in place of strings when passing
   various parameters to Tkinter calls. Automatically imported by the
   main `tkinter` module.

`tkinter.dnd`
   (experimental) Drag-and-drop support for `tkinter`. This will
   become deprecated when it is replaced with the Tk DND.

`turtle`
   Turtle graphics in a Tk window.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.html. Licence: PSF License 2, examples 0BSD.
