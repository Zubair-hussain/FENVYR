# curses --- Terminal handling for character-cell displays: Complex character objects

**`complexchar(text, /, attr=0, pair=0)`**

   A *complex character* (or *complexchar*) is an immutable styled
   character cell: a spacing character optionally followed by combining
   characters, together with a set of attributes and a color pair.

   *text* is the cell's text, *attr* a combination of the
   `WA_* attributes` (equivalent to the matching
   `A_*` constants), and *pair* a color pair number.  Unlike the packed
   `chtype` used by `window.inch` and the `A_*` methods,
   the color pair is stored separately and is not limited to the value that
   fits in a `color_pair`.

   Complex characters are returned by `window.in_wch` and
   `window.getbkgrnd`, and are accepted (along with an integer, a byte
   or a string) by the character-cell methods such as `window.addch`,
   `window.insch`, `window.bkgd`, `window.border`,
   `window.hline` and `window.vline`.  A complex character already
   carries its own rendition, so it cannot be combined with an explicit *attr*
   argument.

   `str` returns the cell's text; two complex characters are equal when
   their text, attributes and color pair all match.

   The same code works on both wide- and narrow-character builds.  On a narrow
   build a cell holds a single character (no combining marks) that must encode to
   one byte in the window's encoding (8-bit locales only), and *pair* is limited
   to the value that fits in a `color_pair`.

   **`attr`**

      The attributes of the character cell (read-only).

   **`pair`**

      The color pair number of the character cell (read-only).

   New in version 3.16

**`complexstr(cells[, attr[, pair]])`**

   A *complex character string* (or *complexstr*) is an immutable sequence of
   styled character cells -- the string counterpart of
   `complexchar` (as `str` is to a single character).

   If *cells* is a string, it is split into character cells (each a spacing
   character optionally followed by combining characters), and *attr* (a
   combination of the `WA_* attributes`) and *pair*
   (a color pair number), if given, are applied to every cell.

   Otherwise *cells* is an iterable whose items are themselves cells, each a
   `complexchar` or a string; each item then carries its own rendition,
   and *attr* and *pair* must be omitted.

   It is returned by `window.in_wchstr`, and accepted by
   `window.addstr`, `window.addnstr`, `window.insstr` and
   `window.insnstr`, so a run read from a window can be written back
   unchanged.

   It behaves like an immutable sequence: `len(s)` is the number of cells,
   `s[i]` is the *i*-th cell as a `complexchar`, slicing and
   concatenation produce new `complexstr` instances, and iterating
   yields the cells.  `str` returns the cells' text joined together, and
   two complex character strings are equal when their cells all match.  It is
   hashable.

   To build or edit a run of cells, use an ordinary `list` of
   `complexchar` (or strings); a `complexstr` is the immutable
   form returned by a read.

   Like `complexchar`, this type works on both wide- and narrow-character
   builds, with the same per-cell limitations on a narrow build.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
