# pathlib --- Object-oriented filesystem paths: Pattern language

The following wildcards are supported in patterns for
`PurePath.full_match`, `Path.glob` and `Path.rglob`:

`**` (entire segment)
  Matches any number of file or directory segments, including zero.
  Note that in `PurePath.full_match`, "`a/**`" does not match
  "`a`", whereas `Path.glob` yields "`a`" for that pattern.
`*` (entire segment)
  Matches one file or directory segment.
`*` (part of a segment)
  Matches any number of non-separator characters, including zero.
`?`
  Matches one non-separator character.
`[seq]`
  Matches one character in *seq*, where *seq* is a sequence of characters.
  Range expressions are supported; for example, `[a-z]` matches any lowercase ASCII letter.
  Multiple ranges can be combined: `[a-zA-Z0-9_]` matches any ASCII letter, digit, or underscore.

`[!seq]`
  Matches one character not in *seq*, where *seq* follows the same rules as above.

For a literal match, wrap the meta-characters in brackets.
For example, `"[?]"` matches the character `"?"`.

The "`**`" wildcard enables recursive globbing. A few examples:

=========================  ===========================================
Pattern                    Meaning
=========================  ===========================================
"`**/*`"                 Any path with at least one segment.
"`**/*.py`"              Any path with a final segment ending "`.py`".
"`assets/**`"            Any path starting with "`assets/`".
"`assets/**/*`"          Any path starting with "`assets/`", excluding "`assets/`" itself.
=========================  ===========================================

**Note:**
   Globbing with the "`**`" wildcard visits every directory in the tree.
   Large directory trees may take a long time to search.

Changed in version 3.13
   Globbing with a pattern that ends with "`**`" returns both files and
   directories. In previous versions, only directories were returned.

In `Path.glob` and `Path.rglob`, a trailing slash may be added to
the pattern to match only directories.

Changed in version 3.11
   Globbing with a pattern that ends with a pathname components separator
   (`os.sep` or `os.altsep`) returns only directories.

---
Source: Python documentation, https://docs.python.org/3/library/pathlib.html. Licence: PSF License 2, examples 0BSD.
