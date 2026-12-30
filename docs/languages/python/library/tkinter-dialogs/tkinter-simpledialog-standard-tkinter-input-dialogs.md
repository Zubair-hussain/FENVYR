# Tkinter dialogs: tkinter.simpledialog --- Standard Tkinter input dialogs

**`tkinter.simpledialog`**

**Source code:** `Lib/tkinter/simpledialog.py`

--------------

The `tkinter.simpledialog` module contains convenience classes and
functions for creating simple modal dialogs to get a value from the user.

**`askfloat(title, prompt, *, initialvalue=None, minvalue=None, maxvalue=None, parent=None, use_ttk=True)`**

              askinteger(title, prompt, *, initialvalue=None, minvalue=None, maxvalue=None, parent=None, use_ttk=True)
              askstring(title, prompt, *, initialvalue=None, show=None, parent=None, use_ttk=True)

   Prompt the user to enter a value of the desired type and return it, or
   `None` if the dialog is cancelled.

   *title* is the dialog title and *prompt* the message shown above the entry.
   *initialvalue* is the value initially placed in the entry.
   *parent* is the window over which the dialog is shown.
   `askinteger` and `askfloat` also accept *minvalue* and
   *maxvalue*, which bound the accepted value.
   `askstring` also accepts *show*, a character used to mask the entered
   text, for example `'*'` to hide a password.
   They use the themed `tkinter.ttk` widgets; pass `use_ttk=False` for
   the classic widgets.

**`Dialog(parent, title=None, *, use_ttk=False)`**

   The base class for custom dialogs.
   Instantiating it shows the dialog modally and returns once the user closes
   it; the entered value is then available in the `result` attribute.
   When *use_ttk* is false (the default), the dialog is built from the classic
   `tkinter` widgets, modelled on the classic `tk_dialog`; when true,
   from the themed `tkinter.ttk` widgets, modelled on the Tk message box.
   The default is classic for compatibility, since the themed widgets set a
   themed background that classic widgets added in `body` would not match.

   Changed in version 3.16
      Added the *use_ttk* parameter.

   **`result`**

      The value produced by `apply`, or `None` if the dialog was
      cancelled.

   **`body(master)`**

      Override to construct the dialog's interface and return the widget that
      should have initial focus.

   **`buttonbox()`**

      Default behaviour adds OK and Cancel buttons. Override for custom button
      layouts.

   **`validate()`**

      Validate the data entered by the user.
      Return true if it is valid, in which case the dialog proceeds to
      `apply`; return false to keep the dialog open.
      The default implementation always returns true; override it to check the
      input.

   **`apply()`**

      Process the data entered by the user, for example by storing it in the
      `result` attribute.
      Called after `validate` succeeds and just before the dialog is
      destroyed.
      The default implementation does nothing; override it to act on or store
      the result.

   **`destroy()`**

      Destroy the dialog window, clearing the reference to the widget that had
      the initial focus.

**`SimpleDialog(master, text='', buttons=[], default=None, cancel=None, title=None, class_=None, *, bitmap=None, detail='', use_ttk=True)`**

   A simple modal dialog that displays the message *text* above a row of push
   buttons given by *buttons*, and returns the index of the button the user
   presses.
   Each entry of *buttons* is either a button label, or a mapping of button
   options such as `{'text': 'OK', 'underline': 0}`; an `underline` option
   makes `Alt` plus the underlined character invoke the button.
   *default* is the index of the default button, activated by the Return key
   when no button has the focus, *cancel* the index returned when the window is
   closed through the window manager, *title* the window title, and *class_*
   the Tk class name of the window.
   *bitmap* is the name of a bitmap displayed beside the message
   (for example `'warning'` or `'question'`); the standard names
   `'error'`, `'info'`, `'question'` and `'warning'` are shown as
   themed icons when *use_ttk* is true.
   *detail* is a secondary message displayed below *text*.
   When *use_ttk* is true (the default), the dialog is built from the themed
   `tkinter.ttk` widgets, modelled on the Tk message box; when false, from
   the classic `tkinter` widgets, modelled on `tk_dialog`.

   Changed in version 3.16
      The dialog is now built from the themed `tkinter.ttk` widgets by
      default, instead of the classic `tkinter` widgets.
      Added the *bitmap*, *detail* and *use_ttk* parameters.
      Entries of *buttons* may be mappings of button options.

   **`go()`**

      Display the dialog, wait until the user presses a button or closes the
      window, and return the index of the chosen button.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.dialogs.html. Licence: PSF License 2, examples 0BSD.
