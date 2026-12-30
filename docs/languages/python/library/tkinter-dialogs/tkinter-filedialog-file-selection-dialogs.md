# Tkinter dialogs: tkinter.filedialog --- File selection dialogs

**`tkinter.filedialog`**

**Source code:** `Lib/tkinter/filedialog.py`

--------------

The `tkinter.filedialog` module provides classes and factory functions for
creating file/directory selection windows.

### Native load/save dialogs

The following classes and functions provide file dialog windows that combine a
native look-and-feel with configuration options to customize behaviour.
The following keyword arguments are applicable to the classes and functions
listed below:

 | *parent* - the window to place the dialog on top of

 | *title* - the title of the window

 | *initialdir* - the directory that the dialog starts in

 | *initialfile* - the file selected upon opening of the dialog

 | *filetypes* - a sequence of (label, pattern) tuples, '*' wildcard is allowed

 | *defaultextension* - default extension to append to file (save dialogs)

 | *multiple* - when true, selection of multiple items is allowed

**Static factory functions**

The below functions when called create a modal, native look-and-feel dialog,
wait for the user's selection, and return it.
The exact return value depends on the function (see below); when the dialog is
cancelled it is the empty value documented for that function -- an empty
string, an empty tuple, an empty list or `None`.

**`askopenfile(mode="r", **options)`**

   Create an `Open` dialog and return the opened file object,
   or `None` if the dialog is cancelled.
   The file is opened in mode *mode* (read-only `'r'` by default).

**`askopenfiles(mode="r", **options)`**

   Create an `Open` dialog and return a list of the opened file objects,
   or an empty list if cancelled.
   The files are opened in mode *mode* (read-only `'r'` by default).

      Opening several files at once is error-prone,
      and the returned list cannot be used in a `with` statement.
      Iterate over the names returned by `askopenfilenames`
      and open them one by one instead.

**`asksaveasfile(mode="w", **options)`**

   Create a `SaveAs` dialog and return the opened file object, or
   `None` if the dialog is cancelled.
   The file is opened in mode *mode* (`'w'` by default).

**`askopenfilename(**options)`**

              askopenfilenames(**options)

   Create an `Open` dialog.
   `askopenfilename` returns the selected filename as a string, or an
   empty string if the dialog is cancelled.
   `askopenfilenames` returns a tuple of the selected filenames, or an
   empty tuple if cancelled.

**`asksaveasfilename(**options)`**

   Create a `SaveAs` dialog and return the selected filename as a
   string, or an empty string if the dialog is cancelled.

**`askdirectory(**options)`**

   Prompt the user to select a directory, and return its path as a string, or
   an empty string if the dialog is cancelled.
   Additional keyword option: *mustexist* - if true, the user may only select
   an existing directory (false by default).

**`Open(master=None, **options)`**

           SaveAs(master=None, **options)
           Directory(master=None, **options)

   The above three classes provide native dialog windows for loading and saving
   files and for selecting a directory.

**Convenience classes**

The below classes are used for creating file/directory windows from scratch.
These do not emulate the native look-and-feel of the platform.

**Note:** The *FileDialog* class should be subclassed for custom event
   handling and behaviour.

**`FileDialog(master, title=None, *, use_ttk=True)`**

   Create a basic file selection dialog.
   Its layout -- a filter entry, side-by-side directory and file lists, and a
   selection entry -- follows the classic Motif file selection dialog.
   When *use_ttk* is true (the default), the dialog is built from the themed
   `tkinter.ttk` widgets; when false, from the classic `tkinter`
   widgets.

   Changed in version 3.16
      The dialog is now built from the themed `tkinter.ttk` widgets by
      default, instead of the classic `tkinter` widgets.
      Added the *use_ttk* parameter.

   **`cancel_command(event=None)`**

      Trigger the termination of the dialog window.

   **`dirs_double_event(event)`**

      Event handler for double-click event on directory.

   **`dirs_select_event(event)`**

      Event handler for click event on directory.

   **`files_double_event(event)`**

      Event handler for double-click event on file.

   **`files_select_event(event)`**

      Event handler for single-click event on file.

   **`filter_command(event=None)`**

      Filter the files by directory.

   **`get_filter()`**

      Retrieve the file filter currently in use.

   **`get_selection()`**

      Retrieve the currently selected item.

   **`go(dir_or_file=os.curdir, pattern="*", default="", key=None)`**

      Render dialog and start event loop.

   **`ok_event(event)`**

      Exit dialog returning current selection.

   **`ok_command()`**

      Called when the user confirms the current selection.
      The base implementation accepts the selection and closes the dialog;
      `LoadFileDialog` and `SaveFileDialog` override it to check
      the selection first.

   **`quit(how=None)`**

      Exit dialog returning filename, if any.

   **`set_filter(dir, pat)`**

      Set the file filter.

   **`set_selection(file)`**

      Update the current file selection to *file*.

**`LoadFileDialog(master, title=None, *, use_ttk=True)`**

   A subclass of FileDialog that creates a dialog window for selecting an
   existing file.

   Changed in version 3.16
      Added the *use_ttk* parameter.

   **`ok_command()`**

      Test that a file is provided and that the selection indicates an
      already existing file.

**`SaveFileDialog(master, title=None, *, use_ttk=True)`**

   A subclass of FileDialog that creates a dialog window for selecting a
   destination file.

   Changed in version 3.16
      Added the *use_ttk* parameter.

   **`ok_command()`**

      Test whether or not the selection points to a valid file that is not a
      directory. Confirmation is required if an already existing file is
      selected.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.dialogs.html. Licence: PSF License 2, examples 0BSD.
