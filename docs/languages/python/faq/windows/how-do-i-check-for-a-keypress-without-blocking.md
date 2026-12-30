# Python on Windows FAQ: How do I check for a keypress without blocking?

Use the `msvcrt` module.  This is a standard Windows-specific extension module.
It defines a function `kbhit()` which checks whether a keyboard hit is
present, and `getch()` which gets one character without echoing it.

---
Source: Python documentation, https://docs.python.org/3/faq/windows.html. Licence: PSF License 2, examples 0BSD.
