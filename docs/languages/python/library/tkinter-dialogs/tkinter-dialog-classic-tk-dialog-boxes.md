# Tkinter dialogs: tkinter.dialog --- Classic Tk dialog boxes

**`tkinter.dialog`**

**Source code:** `Lib/tkinter/dialog.py`

--------------

The `tkinter.dialog` module provides a simple modal dialog box built on
the classic (non-themed) Tk widgets.

**`DIALOG_ICON`**

   The name of a bitmap (`'questhead'`) suitable for use as the *bitmap*
   of a `Dialog`.

**`Dialog(master=None, cnf={}, **kw)`**

   Display a modal dialog box built from the classic (non-themed) Tk widgets
   and wait for the user to press one of its buttons.
   The options, given through *cnf* or as keyword arguments, are all required:
   *title* (the window title), *text* (the message), *bitmap* (the name of a
   bitmap icon, such as `DIALOG_ICON`), *default* (the index of the
   default button) and *strings* (the sequence of button labels).
   After construction, the `num` attribute holds the index of the button
   the user pressed.

   **`destroy()`**

      Do nothing.
      The dialog window is destroyed automatically before the constructor
      returns, so there is nothing left for this method to do.

**See also:**

   Modules `tkinter.messagebox`, `tut-files`

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.dialogs.html. Licence: PSF License 2, examples 0BSD.
