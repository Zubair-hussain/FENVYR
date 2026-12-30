# msvcrt --- Useful routines from the MS VC++ runtime: Console I/O

**`kbhit()`**

   Returns a nonzero value if a keypress is waiting to be read. Otherwise,
   return 0.

**`getch()`**

   Read a keypress and return the resulting character as a byte string.
   Nothing is echoed to the console. This call will block if a keypress
   is not already available, but will not wait for `Enter` to be
   pressed. If the pressed key was a special function key, this will
   return `'\000'` or `'\xe0'`; the next call will return the keycode.
   The `Control-C` keypress cannot be read with this function.

**`getwch()`**

   Wide char variant of `getch`, returning a Unicode value.

**`getche()`**

   Similar to `getch`, but the keypress will be echoed if it represents a
   printable character.

**`getwche()`**

   Wide char variant of `getche`, returning a Unicode value.

**`putch(char)`**

   Print the byte string *char* to the console without buffering.  Raises
   `OSError` on failure, for example when the process has no console
   attached.

   Changed in version 3.16
      Failures are now reported by raising `OSError` instead of being
      silently ignored.

**`putwch(unicode_char)`**

   Wide char variant of `putch`, accepting a Unicode value.

   Changed in version 3.16
      Failures are now reported by raising `OSError` instead of being
      silently ignored.

**`ungetch(char)`**

   Cause the byte string *char* to be "pushed back" into the console buffer;
   it will be the next character read by `getch` or `getche`.

**`ungetwch(unicode_char)`**

   Wide char variant of `ungetch`, accepting a Unicode value.

---
Source: Python documentation, https://docs.python.org/3/library/msvcrt.html. Licence: PSF License 2, examples 0BSD.
