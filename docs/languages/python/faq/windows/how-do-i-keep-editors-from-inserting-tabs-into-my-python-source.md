# Python on Windows FAQ: How do I keep editors from inserting tabs into my Python source?

The FAQ does not recommend using tabs, and the Python style guide, `8`,
recommends 4 spaces for distributed Python code; this is also the Emacs
python-mode default.

Under any editor, mixing tabs and spaces is a bad idea.  MSVC is no different in
this respect, and is easily configured to use spaces: Take `Tools
--> Options --> Tabs`, and for file type "Default" set "Tab size" and "Indent
size" to 4, and select the "Insert spaces" radio button.

Python raises `IndentationError` or `TabError` if mixed tabs
and spaces are causing problems in leading whitespace.
You may also run the `tabnanny` module to check a directory tree
in batch mode.

---
Source: Python documentation, https://docs.python.org/3/faq/windows.html. Licence: PSF License 2, examples 0BSD.
