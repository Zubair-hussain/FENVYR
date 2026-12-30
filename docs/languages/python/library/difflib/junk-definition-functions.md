# difflib --- Helpers for computing deltas: Junk definition functions

**`IS_LINE_JUNK(line)`**

   Return `True` for ignorable lines.  The line *line* is ignorable if *line* is
   blank or contains a single `'#'`, otherwise it is not ignorable.  Used as a
   default for parameter *linejunk* in `ndiff` in older versions.

**`IS_CHARACTER_JUNK(ch)`**

   Return `True` for ignorable characters.  The character *ch* is ignorable if *ch*
   is a space or tab, otherwise it is not ignorable.  Used as a default for
   parameter *charjunk* in `ndiff`.

---
Source: Python documentation, https://docs.python.org/3/library/difflib.html. Licence: PSF License 2, examples 0BSD.
