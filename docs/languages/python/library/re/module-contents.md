# re --- Regular expression operations: Module contents

The module defines several functions, constants, and an exception. Some of the
functions are simplified versions of the full featured methods for compiled
regular expressions.  Most non-trivial applications always use the compiled
form.

### Flags

Changed in version 3.6
   Flag constants are now instances of `RegexFlag`, which is a subclass of
   `enum.IntFlag`.

**`RegexFlag`**

   An `enum.IntFlag` class containing the regex options listed below.

   New in version 3.11 - added to `__all__`

**`A`**

          ASCII

   Make `\w`, `\W`, `\b`, `\B`, `\d`, `\D`, `\s` and `\S`
   perform ASCII-only matching instead of full Unicode matching.  This is only
   meaningful for Unicode (str) patterns, and is ignored for bytes patterns.

   Corresponds to the inline flag `(?a)`.

   **Note:**

      The `re.U` flag still exists for backward compatibility,
      but is redundant in Python 3 since
      matches are Unicode by default for `str` patterns,
      and Unicode matching isn't allowed for bytes patterns.
      `re.UNICODE` and the inline flag `(?u)` are similarly redundant.

**`DEBUG`**

   Display debug information about compiled expression.

   No corresponding inline flag.

**`I`**

          IGNORECASE

   Perform case-insensitive matching;
   expressions like `[A-Z]` will also  match lowercase letters.
   Full Unicode matching (such as `Ü` matching `ü`)
   also works unless the `re.ASCII` flag
   is used to disable non-ASCII matches.
   The current locale does not change the effect of this flag
   unless the `re.LOCALE` flag is also used.

   Corresponds to the inline flag `(?i)`.

   Note that when the Unicode patterns `[a-z]` or `[A-Z]` are used in
   combination with the `IGNORECASE` flag, they will match the 52 ASCII
   letters and 4 additional non-ASCII letters: 'İ' (U+0130, Latin capital
   letter I with dot above), 'ı' (U+0131, Latin small letter dotless i),
   'ſ' (U+017F, Latin small letter long s) and 'K' (U+212A, Kelvin sign).
   If the `re.ASCII` flag is used, only letters 'a' to 'z'
   and 'A' to 'Z' are matched.

**`L`**

          LOCALE

   Make `\w`, `\W`, `\b`, `\B` and case-insensitive matching
   dependent on the current locale.
   This flag can be used only with bytes patterns.

   Corresponds to the inline flag `(?L)`.

   **Warning:**

      This flag is discouraged; consider Unicode matching instead.
      The locale mechanism is very unreliable
      as it only handles one "culture" at a time
      and only works with 8-bit locales.
      Unicode matching is enabled by default for Unicode (str) patterns
      and it is able to handle different locales and languages.

   Changed in version 3.6
      `re.LOCALE` can be used only with bytes patterns
      and is not compatible with `re.ASCII`.

   Changed in version 3.7
      Compiled regular expression objects with the `re.LOCALE` flag
      no longer depend on the locale at compile time.
      Only the locale at matching time affects the result of matching.

**`M`**

          MULTILINE

   When specified, the pattern character `'^'` matches at the beginning of the
   string and at the beginning of each line (immediately following each newline);
   and the pattern character `'$'` matches at the end of the string and at the
   end of each line (immediately preceding each newline).  By default, `'^'`
   matches only at the beginning of the string, and `'$'` only at the end of the
   string and immediately before the newline (if any) at the end of the string.

   Corresponds to the inline flag `(?m)`.

**`NOFLAG`**

   Indicates no flag being applied, the value is `0`.  This flag may be used
   as a default value for a function keyword argument or as a base value that
   will be conditionally ORed with other flags.  Example of use as a default
   value:

```python
def myfunc(pattern, text, flag=re.NOFLAG):
    return re.search(pattern, text, flag)
```

   New in version 3.11

**`S`**

          DOTALL

   Make the `'.'` special character match any character at all, including a
   newline; without this flag, `'.'` will match anything *except* a newline.

   Corresponds to the inline flag `(?s)`.

**`U`**

          UNICODE

   In Python 3, Unicode characters are matched by default
   for `str` patterns.
   This flag is therefore redundant with **no effect**
   and is only kept for backward compatibility.

   See `re.ASCII` to restrict matching to ASCII characters instead.

**`X`**

          VERBOSE

   This flag allows you to write regular expressions that look nicer and are
   more readable by allowing you to visually separate logical sections of the
   pattern and add comments. Whitespace within the pattern is ignored, except
   when in a character class, or when preceded by an unescaped backslash,
   or within tokens like `*?`, `(?:` or `(?P<...>`. For example, `(? :`
   and `* ?` are not allowed.
   When a line contains a `#` that is not in a character class and is not
   preceded by an unescaped backslash, all characters from the leftmost such
   `#` through the end of the line are ignored.

   This means that the two following regular expression objects that match a
   decimal number are functionally equal:

```python
a = re.compile(r"""\d +  # the integral part
                   \.    # the decimal point
                   \d *  # some fractional digits""", re.X)
b = re.compile(r"\d+\.\d*")
```

   Corresponds to the inline flag `(?x)`.

### Functions

**`compile(pattern, flags=0)`**

   Compile a regular expression pattern into a `regular expression object`, which can be used for matching using its
   `Pattern.prefixmatch`,
   `Pattern.search`, and other methods, described below.

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   The sequence

```python
prog = re.compile(pattern)
result = prog.search(string)
```

   is equivalent to

```python
result = re.search(pattern, string)
```

   but using `re.compile` and saving the resulting regular expression
   object for reuse is more efficient when the expression will be used several
   times in a single program.

   **Note:**

      The compiled versions of the most recent patterns passed to
      `re.compile` and the module-level matching functions are cached, so
      programs that use only a few regular expressions at a time needn't worry
      about compiling regular expressions.

**`search(pattern, string, flags=0)`**

   Scan through *string* looking for the first location where the regular expression
   *pattern* produces a match, and return a corresponding `re.Match`. Return
   `None` if no position in the string matches the pattern; note that this is
   different from finding a zero-length match at some point in the string.

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

**`prefixmatch(pattern, string, flags=0)`**

   If zero or more characters at the beginning of *string* match the regular
   expression *pattern*, return a corresponding `re.Match`.  Return
   `None` if the string does not match the pattern; note that this is
   different from a zero-length match.

   **Note:**

      Even in `MULTILINE` mode, this will only match at the
      beginning of the string and not at the beginning of each line.

   If you want to locate a match anywhere in *string*, use `search`
   instead (see also `search-vs-match`).

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   This function now has two names and has long been known as
   `re.match`.  Use that name when you need to retain compatibility with
   older Python versions.

   New in version 3.15

**`match(pattern, string, flags=0)`**

      `re.match` has been `soft deprecated` in favor of
      the alternate `re.prefixmatch` name of this API which is
      more explicitly descriptive. Use it to better
      express intent. The norm in other languages and regular expression
      implementations is to use the term *match* to refer to the behavior of
      what Python has always called `re.search`.
      See `prefixmatch-vs-match`.

**`fullmatch(pattern, string, flags=0)`**

   If the whole *string* matches the regular expression *pattern*, return a
   corresponding `re.Match`.  Return `None` if the string does not match
   the pattern; note that this is different from a zero-length match.

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   New in version 3.4

**`split(pattern, string, maxsplit=0, flags=0)`**

   Split *string* by the occurrences of *pattern*.  If capturing parentheses are
   used in *pattern*, then the text of all groups in the pattern are also returned
   as part of the resulting list. If *maxsplit* is nonzero, at most *maxsplit*
   splits occur, and the remainder of the string is returned as the final element
   of the list.

```python
>>> re.split(r'\W+', 'Words, words, words.')
['Words', 'words', 'words', '']
>>> re.split(r'(\W+)', 'Words, words, words.')
['Words', ', ', 'words', ', ', 'words', '.', '']
>>> re.split(r'\W+', 'Words, words, words.', maxsplit=1)
['Words', 'words, words.']
>>> re.split('[a-f]+', '0a3B9', flags=re.IGNORECASE)
['0', '3', '9']
```

   If there are capturing groups in the separator and it matches at the start of
   the string, the result will start with an empty string.  The same holds for
   the end of the string:

```python
>>> re.split(r'(\W+)', '...words, words...')
['', '...', 'words', ', ', 'words', '...', '']
```

   That way, separator components are always found at the same relative
   indices within the result list.

   Adjacent empty matches are not possible, but an empty match can occur
   immediately after a non-empty match.

```python
>>> re.split(r'\b', 'Words, words, words.')
['', 'Words', ', ', 'words', ', ', 'words', '.']
>>> re.split(r'\W*', '...words...')
['', '', 'w', 'o', 'r', 'd', 's', '', '']
>>> re.split(r'(\W*)', '...words...')
['', '...', '', '', 'w', '', 'o', '', 'r', '', 'd', '', 's', '...', '', '', '']
```

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   Changed in version 3.1
      Added the optional flags argument.

   Changed in version 3.7
      Added support of splitting on a pattern that could match an empty string.

   Deprecated since version 3.13
      Passing *maxsplit* and *flags* as positional arguments is deprecated.
      In future Python versions they will be
      `keyword-only parameters`.

**`findall(pattern, string, flags=0)`**

   Return all non-overlapping matches of *pattern* in *string*, as a list of
   strings or tuples.  The *string* is scanned left-to-right, and matches
   are returned in the order found.  Empty matches are included in the result.

   The result depends on the number of capturing groups in the pattern.
   If there are no groups, return a list of strings matching the whole
   pattern.  If there is exactly one group, return a list of strings
   matching that group.  If multiple groups are present, return a list
   of tuples of strings matching the groups.  Non-capturing groups do not
   affect the form of the result.

      >>> re.findall(r'\bf[a-z]*', 'which foot or hand fell fastest')
      ['foot', 'fell', 'fastest']
      >>> re.findall(r'(\w+)=(\d+)', 'set width=20 and height=10')
      [('width', '20'), ('height', '10')]

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   Changed in version 3.7
      Non-empty matches can now start just after a previous empty match.

**`finditer(pattern, string, flags=0)`**

   Return an `iterator` yielding `re.Match` objects over
   all non-overlapping matches for the RE *pattern* in *string*.  The *string*
   is scanned left-to-right, and matches are returned in the order found.  Empty
   matches are included in the result.

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   Changed in version 3.7
      Non-empty matches can now start just after a previous empty match.

**`sub(pattern, repl, string, count=0, flags=0)`**

   Return the string obtained by replacing the leftmost non-overlapping occurrences
   of *pattern* in *string* by the replacement *repl*.  If the pattern isn't found,
   *string* is returned unchanged.  *repl* can be a string or a function; if it is
   a string, any backslash escapes in it are processed.  That is, `\n` is
   converted to a single newline character, `\r` is converted to a carriage return, and
   so forth.  Unknown escapes of ASCII letters are reserved for future use and
   treated as errors.  Other unknown escapes such as `\&` are left alone.
   Backreferences, such
   as `\6`, are replaced with the substring matched by group 6 in the pattern.
   For example:

```python
>>> re.sub(r'def\s+([a-zA-Z_][a-zA-Z_0-9]*)\s*\(\s*\):',
...        r'static PyObject*\npy_\1(void)\n{',
...        'def myfunc():')
'static PyObject*\npy_myfunc(void)\n{'
```

   If *repl* is a function, it is called for every non-overlapping occurrence of
   *pattern*.  The function takes a single `re.Match` argument, and returns
   the replacement string.  For example:

```python
>>> def dashrepl(matchobj):
...     if matchobj.group(0) == '-': return ' '
...     else: return '-'
...
>>> re.sub('-{1,2}', dashrepl, 'pro----gram-files')
'pro--gram files'
>>> re.sub(r'\sAND\s', ' & ', 'Baked Beans And Spam', flags=re.IGNORECASE)
'Baked Beans & Spam'
```

   The pattern may be a string or a `re.Pattern`.

   The optional argument *count* is the maximum number of pattern occurrences to be
   replaced; *count* must be a non-negative integer.  If omitted or zero, all
   occurrences will be replaced.

   Adjacent empty matches are not possible, but an empty match can occur
   immediately after a non-empty match.
   As a result, `sub('x*', '-', 'abxd')` returns `'-a-b--d-'`
   instead of `'-a-b-d-'`.

   In string-type *repl* arguments, in addition to the character escapes and
   backreferences described above,
   `\g<name>` will use the substring matched by the group named `name`, as
   defined by the `(?P<name>...)` syntax. `\g<number>` uses the corresponding
   group number; `\g<2>` is therefore equivalent to `\2`, but isn't ambiguous
   in a replacement such as `\g<2>0`.  `\20` would be interpreted as a
   reference to group 20, not a reference to group 2 followed by the literal
   character `'0'`.  The backreference `\g<0>` substitutes in the entire
   substring matched by the RE.

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

   Changed in version 3.1
      Added the optional flags argument.

   Changed in version 3.5
      Unmatched groups are replaced with an empty string.

   Changed in version 3.6
      Unknown escapes in *pattern* consisting of `'\'` and an ASCII letter
      now are errors.

   Changed in version 3.7
      Unknown escapes in *repl* consisting of `'\'` and an ASCII letter
      now are errors.
      An empty match can occur immediately after a non-empty match.

   Changed in version 3.12
      Group *id* can only contain ASCII digits.
      In `bytes` replacement strings, group *name* can only contain bytes
      in the ASCII range (`b'\x00'`-`b'\x7f'`).

   Deprecated since version 3.13
      Passing *count* and *flags* as positional arguments is deprecated.
      In future Python versions they will be
      `keyword-only parameters`.

**`subn(pattern, repl, string, count=0, flags=0)`**

   Perform the same operation as `sub`, but return a tuple ``(new_string,
   number_of_subs_made)``.

   The expression's behaviour can be modified by specifying a *flags* value.
   Values can be any of the flags variables, combined using bitwise OR
   (the `|` operator).

**`escape(pattern)`**

   Escape special characters in *pattern*.
   This is useful if you want to match an arbitrary literal string that may
   have regular expression metacharacters in it.  For example:

```python
>>> print(re.escape('https://www.python.org'))
https://www\.python\.org

>>> legal_chars = string.ascii_lowercase + string.digits + "!#$%&'*+-.^_`|~:"
>>> print('[%s]+' % re.escape(legal_chars))
[abcdefghijklmnopqrstuvwxyz0123456789!\#\$%\&'\*\+\-\.\^_`\|\~:]+

>>> operators = ['+', '-', '*', '/', '**']
>>> print('|'.join(map(re.escape, sorted(operators, reverse=True))))
/|\-|\+|\*\*|\*
```

   This function must not be used for the replacement string in `sub`
   and `subn`, only backslashes should be escaped.  For example:

```python
>>> digits_re = r'\d+'
>>> sample = '/usr/sbin/sendmail - 0 errors, 12 warnings'
>>> print(re.sub(digits_re, digits_re.replace('\\', r'\\'), sample))
/usr/sbin/sendmail - \d+ errors, \d+ warnings
```

   Changed in version 3.3
      The `'_'` character is no longer escaped.

   Changed in version 3.7
      Only characters that can have special meaning in a regular expression
      are escaped. As a result, `'!'`, `'"'`, `'%'`, `"'"`, `','`,
      `'/'`, `':'`, `';'`, `'<'`, `'='`, `'>'`, `'@'`, and
      `"`"` are no longer escaped.

**`purge()`**

   Clear the regular expression cache.

### Exceptions

**`PatternError(msg, pattern=None, pos=None)`**

   Exception raised when a string passed to one of the functions here is not a
   valid regular expression (for example, it might contain unmatched parentheses)
   or when some other error occurs during compilation or matching.  It is never an
   error if a string contains no match for a pattern.  The `PatternError` instance has
   the following additional attributes:

   **`msg`**

      The unformatted error message.

   **`pattern`**

      The regular expression pattern.

   **`pos`**

      The index in *pattern* where compilation failed (may be `None`).

   **`lineno`**

      The line corresponding to *pos* (may be `None`).

   **`colno`**

      The column corresponding to *pos* (may be `None`).

   Changed in version 3.5
      Added additional attributes.

   Changed in version 3.13
      `PatternError` was originally named `error`; the latter is kept as an alias for
      backward compatibility.

---
Source: Python documentation, https://docs.python.org/3/library/re.html. Licence: PSF License 2, examples 0BSD.
