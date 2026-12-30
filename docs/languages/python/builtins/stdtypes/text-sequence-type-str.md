# Built-in Types: Text Sequence Type --- str

Textual data in Python is handled with `str` objects, or `strings`.
Strings are immutable
`sequences` of Unicode code points.  String literals are
written in a variety of ways:

* Single quotes: `'allows embedded "double" quotes'`
* Double quotes: `"allows embedded 'single' quotes"`
* Triple quoted: `'''Three single quotes'''`, `"""Three double quotes"""`

Triple quoted strings may span multiple lines - all associated whitespace will
be included in the string literal.

String literals that are part of a single expression and have only whitespace
between them will be implicitly converted to a single string literal. That
is, `("spam " "eggs") == "spam eggs"`.

See `strings` for more about the various forms of string literal,
including supported `escape sequences`, and the `r` ("raw") prefix that
disables most escape sequence processing.

Strings may also be created from other objects using the `str`
constructor.

Since there is no separate "character" type, indexing a string produces
strings of length 1. That is, for a non-empty string *s*, `s[0] == s[0:1]`.

There is also no mutable string type, but `str.join` or
`io.StringIO` can be used to efficiently construct strings from
multiple fragments.

Changed in version 3.3
   For backwards compatibility with the Python 2 series, the `u` prefix is
   once again permitted on string literals. It has no effect on the meaning
   of string literals and cannot be combined with the `r` prefix.

**`str(*, encoding='utf-8', errors='strict')`**

           str(object)
           str(object, encoding, errors='strict')
           str(object, *, errors)

   Return a `string` version of *object*.  If *object* is not
   provided, returns the empty string.  Otherwise, the behavior of `str()`
   depends on whether *encoding* or *errors* is given, as follows.

   If neither *encoding* nor *errors* is given, `str(object)` returns
   `type(object).__str__(object)`,
   which is the "informal" or nicely
   printable string representation of *object*.  For string objects, this is
   the string itself.  If *object* does not have a `object.__str__`
   method, then `str` falls back to returning
   `repr(object)`.

   If at least one of *encoding* or *errors* is given, *object* should be a
   `bytes-like object` (e.g. `bytes` or `bytearray`).  In
   this case, if *object* is a `bytes` (or `bytearray`) object,
   then `str(bytes, encoding, errors)` is equivalent to
   `bytes.decode(encoding, errors)`.  Otherwise, the bytes
   object underlying the buffer object is obtained before calling
   `bytes.decode`.  See `binaryseq` and
   `bufferobjects` for information on buffer objects.

   Passing a `bytes` object to `str` without the *encoding*
   or *errors* arguments falls under the first case of returning the informal
   string representation (see also the `-b` command-line option to
   Python).  For example:

```python
>>> str(b'Zoot!')
"b'Zoot!'"
```

   For more information on the `str` class and its methods, see
   `textseq` and the `string-methods` section below.  To output
   formatted strings, see the `f-strings` and `formatstrings`
   sections.  In addition, see the `stringservices` section.

### String Methods

Strings implement all of the `common` sequence
operations, along with the additional methods described below.

Strings also support two styles of string formatting, one providing a large
degree of flexibility and customization (see `str.format`,
`formatstrings` and `string-formatting`) and the other based on C
`printf` style formatting that handles a narrower range of types and is
slightly harder to use correctly, but is often faster for the cases it can
handle (`old-string-formatting`).

The `textservices` section of the standard library covers a number of
other modules that provide various text related utilities (including regular
expression support in the `re` module).

**`str.capitalize()`**

   Return a copy of the string with its first character capitalized and the
   rest lowercased. For example:

```python
>>> 'PYTHON IS AMAZING'.capitalize()
'Python is amazing'
>>> 'ǋemačka starts With a non-ASCII digraph'.capitalize()
'ǋemačka starts with a non-ascii digraph'
```

   See also `title`.

   Changed in version 3.8
      The first character is now put into titlecase rather than uppercase.
      This means that characters like digraphs will only have their first
      letter capitalized, instead of the full character.

**`str.casefold()`**

   Return a casefolded copy of the string. Casefolded strings may be used for
   caseless matching.

   Casefolding is similar to lowercasing but more aggressive because it is
   intended to remove all case distinctions in a string. For example, the German
   lowercase letter `'ß'` is equivalent to `"ss"`. Since it is already
   lowercase, `lower` would do nothing to `'ß'`; `casefold`
   converts it to `"ss"`.
   For example:

```python
>>> 'straße'.lower()
'straße'
>>> 'straße'.casefold()
'strasse'
```

   The casefolding algorithm is [described in section 3.13.3 'Default Case
   Folding' of the Unicode Standard](https://www.unicode.org/versions/Unicode18.0.0/core-spec/chapter-3/#G53253).

   New in version 3.3

**`str.center(width, fillchar=' ', /)`**

   Return centered in a string of length *width*. Padding is done using the
   specified *fillchar* (default is an ASCII space). The original string is
   returned if *width* is less than or equal to `len(s)`.  For example:

```python
>>> 'Python'.center(10)
'  Python  '
>>> 'Python'.center(10, '-')
'--Python--'
>>> 'Python'.center(4)
'Python'
```

**`str.count(sub[, start[, end]])`**

   Return the number of non-overlapping occurrences of substring *sub* in the
   range [*start*, *end*].  Optional arguments *start* and *end* are
   interpreted as in slice notation.

   If *sub* is empty, returns the number of empty strings between characters
   which is the length of the string plus one. For example:

```python
>>> 'spam, spam, spam'.count('spam')
3
>>> 'spam, spam, spam'.count('spam', 5)
2
>>> 'spam, spam, spam'.count('spam', 5, 10)
1
>>> 'spam, spam, spam'.count('eggs')
0
>>> 'spam, spam, spam'.count('')
17
```

**`str.encode(encoding="utf-8", errors="strict")`**

   Return the string encoded to `bytes`.

   *encoding* defaults to `'utf-8'`;
   see `standard-encodings` for possible values.

   *errors* controls how encoding errors are handled.
   If `'strict'` (the default), a `UnicodeError` exception is raised.
   Other possible values are `'ignore'`,
   `'replace'`, `'xmlcharrefreplace'`, `'backslashreplace'` and any
   other name registered via `codecs.register_error`.
   See `error-handlers` for details.

   For performance reasons, the value of *errors* is not checked for validity
   unless an encoding error actually occurs,
   `devmode` is enabled
   or a `debug build` is used.
   For example:

```python
>>> encoded_str_to_bytes = 'Python'.encode()
>>> type(encoded_str_to_bytes)
<class 'bytes'>
>>> encoded_str_to_bytes
b'Python'
```

   Changed in version 3.1
      Added support for keyword arguments.

   Changed in version 3.9
      The value of the *errors* argument is now checked in `devmode` and
      in `debug mode`.

**`str.endswith(suffix[, start[, end]])`**

   Return `True` if the string ends with the specified *suffix*, otherwise return
   `False`.  *suffix* can also be a tuple of suffixes to look for.  With optional
   *start*, test beginning at that position.  With optional *end*, stop comparing
   at that position. Using *start* and *end* is equivalent to
   `str[start:end].endswith(suffix)`. For example:

```python
>>> 'Python'.endswith('on')
True
>>> 'a tuple of suffixes'.endswith(('at', 'in'))
False
>>> 'a tuple of suffixes'.endswith(('at', 'es'))
True
>>> 'Python is amazing'.endswith('is', 0, 9)
True
```

   See also `startswith` and `removesuffix`.

**`str.expandtabs(tabsize=8)`**

   Return a copy of the string where all tab characters are replaced by one or
   more spaces, depending on the current column and the given tab size.  Tab
   positions occur every *tabsize* characters (default is 8, giving tab
   positions at columns 0, 8, 16 and so on).  To expand the string, the current
   column is set to zero and the string is examined character by character.  If
   the character is a tab (`\t`), one or more space characters are inserted
   in the result until the current column is equal to the next tab position.
   (The tab character itself is not copied.)  If the character is a newline
   (`\n`) or return (`\r`), it is copied and the current column is reset to
   zero.  Any other character is copied unchanged and the current column is
   incremented by one regardless of how the character is represented when
   printed. For example:

```python
>>> '01\t012\t0123\t01234'.expandtabs()
'01      012     0123    01234'
>>> '01\t012\t0123\t01234'.expandtabs(4)
'01  012 0123    01234'
>>> print('01\t012\n0123\t01234'.expandtabs(4))
01  012
0123    01234
```

**`str.find(sub[, start[, end]])`**

   Return the lowest index in the string where substring *sub* is found within
   the slice `s[start:end]`.  Optional arguments *start* and *end* are
   interpreted as in slice notation.  Return `-1` if *sub* is not found.
   For example:

```python
>>> 'spam, spam, spam'.find('sp')
0
>>> 'spam, spam, spam'.find('sp', 5)
6
```

   See also `rfind` and `index`.

   **Note:**

      The `str.find` method should be used only if you need to know the
      position of *sub*.  To check if *sub* is a substring or not, use the
      `in` operator:

```python
>>> 'Py' in 'Python'
True
```

**`str.format(*args, **kwargs)`**

   Perform a string formatting operation.  The string on which this method is
   called can contain literal text or replacement fields delimited by braces
   `{}`.  Each replacement field refers to a positional argument (numbered
   explicitly or automatically) or a keyword argument.  Returns a copy of
   the string where each replacement field is replaced with the string value of
   the corresponding argument. For example:

```python
>>> "The sum of {} + {} is {}".format(1, 2, 1+2)
'The sum of 1 + 2 is 3'
>>> "{1} expects the {0} Inquisition!".format("Spanish", "Nobody")
'Nobody expects the Spanish Inquisition!'
>>> "The sum of {a} + {b} is {answer}".format(answer=1+2, a=1, b=2)
'The sum of 1 + 2 is 3'
```

   See `formatstrings` for a description of the various formatting options
   that can be specified in format strings.

   **Note:**
      When formatting a number (`int`, `float`, `complex`,
      `decimal.Decimal` and subclasses) with the `n` type
      (ex: `'{:n}'.format(1234)`), the function temporarily sets the
      `LC_CTYPE` locale to the `LC_NUMERIC` locale to decode
      `decimal_point` and `thousands_sep` fields of `localeconv` if
      they are non-ASCII or longer than 1 byte, and the `LC_NUMERIC` locale is
      different than the `LC_CTYPE` locale.  This temporary change affects
      other threads.

   Changed in version 3.7
      When formatting a number with the `n` type, the function sets
      temporarily the `LC_CTYPE` locale to the `LC_NUMERIC` locale in some
      cases.

**`str.format_map(mapping, /)`**

   Similar to `str.format(**mapping)`, except that `mapping` is
   used directly and not copied to a `dict`.  This is useful
   if for example `mapping` is a dict subclass:

   >>> class Default(dict):
   ...     def __missing__(self, key):
   ...         return key
   ...
   >>> '{name} was born in {country}'.format_map(Default(name='Guido'))
   'Guido was born in country'

   New in version 3.2

**`str.index(sub[, start[, end]])`**

   Like `str.find`, but raise `ValueError` when the substring is
   not found. For example:

```python
>>> 'spam, spam, spam'.index('spam')
0
>>> 'spam, spam, spam'.index('eggs')
Traceback (most recent call last):
  File "<python-input-0>", line 1, in <module>
    'spam, spam, spam'.index('eggs')
    ~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^
ValueError: substring not found
```

   See also `rindex`.

**`str.isalnum()`**

   Return `True` if all characters in the string are alphanumeric and there is at
   least one character, `False` otherwise.  A character `c` is alphanumeric if one
   of the following returns `True`: `c.isalpha()`, `c.isdecimal()`,
   `c.isdigit()`, or `c.isnumeric()`. For example:

```python
>>> 'abc123'.isalnum()
True
>>> 'abc123!@#'.isalnum()
False
>>> ''.isalnum()
False
>>> ' '.isalnum()
False
```

**`str.isalpha()`**

   Return `True` if all characters in the string are alphabetic and there is at least
   one character, `False` otherwise.  Alphabetic characters are those characters defined
   in the Unicode character database as "Letter", i.e., those with general category
   property being one of "Lm", "Lt", "Lu", "Ll", or "Lo".  Note that this is different
   from the [Alphabetic property defined in section 4.10 'Letters, Alphabetic, and
   Ideographic' of the Unicode Standard](https://www.unicode.org/versions/Unicode18.0.0/core-spec/chapter-4/#G91002).
   For example:

```python
>>> 'Letters and spaces'.isalpha()
False
>>> 'LettersOnly'.isalpha()
True
>>> 'µ'.isalpha()  # non-ASCII characters can be considered alphabetical too
True
```

   See `unicode-properties`.

**`str.isascii()`**

   Return `True` if the string is empty or all characters in the string are ASCII,
   `False` otherwise.
   ASCII characters have code points in the range U+0000-U+007F. For example:

```python
>>> 'ASCII characters'.isascii()
True
>>> 'µ'.isascii()
False
```

   New in version 3.7

**`str.isdecimal()`**

   Return `True` if all characters in the string are decimal
   characters and there is at least one character, `False`
   otherwise. Decimal characters are those that can be used to form
   numbers in base 10, such as U+0660, ARABIC-INDIC DIGIT
   ZERO.  Formally a decimal character is a character in the Unicode
   General Category "Nd". For example:

```python
>>> '0123456789'.isdecimal()
True
>>> '٠١٢٣٤٥٦٧٨٩'.isdecimal()  # Arabic-Indic digits zero to nine
True
>>> 'alphabetic'.isdecimal()
False
```

**`str.isdigit()`**

   Return `True` if all characters in the string are digits and there is at least one
   character, `False` otherwise.  Digits include decimal characters and digits that need
   special handling, such as the compatibility superscript digits.
   This covers digits which cannot be used to form numbers in base 10,
   like the [Kharosthi numbers](https://en.wikipedia.org/wiki/Kharosthi#Numerals).
   Formally, a digit is a character that has the
   property value Numeric_Type=Digit or Numeric_Type=Decimal.

   For example:

```python
>>> '0123456789'.isdigit()
True
>>> '٠١٢٣٤٥٦٧٨٩'.isdigit()  # Arabic-Indic digits zero to nine
True
>>> '⅕'.isdigit()  # Vulgar fraction one fifth
False
>>> '²'.isdecimal(), '²'.isdigit(),  '²'.isnumeric()
(False, True, True)
```

   See also `isdecimal` and `isnumeric`.

**`str.isidentifier()`**

   Return `True` if the string is a valid identifier according to the language
   definition, section `identifiers`.

   `keyword.iskeyword` can be used to test whether string `s` is a reserved
   identifier, such as `def` and `class`.

   Example:

```python
>>> from keyword import iskeyword

>>> 'hello'.isidentifier(), iskeyword('hello')
(True, False)
>>> 'def'.isidentifier(), iskeyword('def')
(True, True)
```

**`str.islower()`**

   Return `True` if all cased characters [4]_ in the string are lowercase and
   there is at least one cased character, `False` otherwise.

   For example:

```python
>>> 'banana'.islower()
True
>>> 'BANANA'.islower()
False
>>> 'baNana'.islower()
False
>>> ' '.islower()
False
>>> ''.islower()
False
```

   See also `isupper` and `lower`.

**`str.isnumeric()`**

   Return `True` if all characters in the string are numeric
   characters, and there is at least one character, `False`
   otherwise. Numeric characters include digit characters, and all characters
   that have the Unicode numeric value property, e.g. U+2155,
   VULGAR FRACTION ONE FIFTH.  Formally, numeric characters are those with the property
   value Numeric_Type=Digit, Numeric_Type=Decimal or Numeric_Type=Numeric.
   For example:

```python
>>> '0123456789'.isnumeric()
True
>>> '٠١٢٣٤٥٦٧٨٩'.isnumeric()  # Arabic-Indic digits zero to nine
True
>>> '⅕'.isnumeric()  # Vulgar fraction one fifth
True
>>> '²'.isdecimal(), '²'.isdigit(),  '²'.isnumeric()
(False, True, True)
```

   See also `isdecimal` and `isdigit`.

**`str.isprintable()`**

   Return `True` if all characters in the string are printable, `False` if it
   contains at least one non-printable character.

   Here "printable" means the character is suitable for `repr` to use in
   its output; "non-printable" means that `repr` on built-in types will
   hex-escape the character.  It has no bearing on the handling of strings
   written to `sys.stdout` or `sys.stderr`.

   The printable characters are those which in the Unicode character database
   (see `unicodedata`) have a general category in group Letter, Mark,
   Number, Punctuation, or Symbol (L, M, N, P, or S); plus the ASCII space 0x20.
   Nonprintable characters are those in group Separator or Other (Z or C),
   except the ASCII space.

   For example:

```python
>>> ''.isprintable(), ' '.isprintable()
(True, True)
>>> '\t'.isprintable(), '\n'.isprintable()
(False, False)
```

   See also `isspace`.

**`str.isspace()`**

   Return `True` if there are only whitespace characters in the string and there is
   at least one character, `False` otherwise.

   For example:

```python
>>> ''.isspace()
False
>>> ' '.isspace()
True
>>> '\t\n'.isspace() # TAB and BREAK LINE
True
>>> '\u3000'.isspace() # IDEOGRAPHIC SPACE
True
```

   A character is *whitespace* if in the Unicode character database
   (see `unicodedata`), either its general category is `Zs`
   ("Separator, space"), or its bidirectional class is one of `WS`,
   `B`, or `S`.

   See also `isprintable`.

**`str.istitle()`**

   Return `True` if the string is a titlecased string and there is at least one
   character, for example uppercase characters may only follow uncased characters
   and lowercase characters only cased ones.  Return `False` otherwise.

   For example:

```python
>>> 'Spam, Spam, Spam'.istitle()
True
>>> 'spam, spam, spam'.istitle()
False
>>> 'SPAM, SPAM, SPAM'.istitle()
False
```

   See also `title`.

**`str.isupper()`**

   Return `True` if all cased characters [4]_ in the string are uppercase and
   there is at least one cased character, `False` otherwise.

   For example:

```python
>>> 'BANANA'.isupper()
True
>>> 'banana'.isupper()
False
>>> 'baNana'.isupper()
False
>>> ' '.isupper()
False
>>> ''.isupper()
False
```

   See also `islower` and `upper`.

**`str.join(iterable, /)`**

   Return a string which is the concatenation of the strings in *iterable*.
   A `TypeError` will be raised if there are any non-string values in
   *iterable*, including `bytes` objects.  The separator between
   elements is the string providing this method. For example:

```python
>>> ', '.join(['spam', 'spam', 'spam'])
'spam, spam, spam'
>>> '-'.join('Python')
'P-y-t-h-o-n'
```

   See also `split`.

**`str.ljust(width, fillchar=' ', /)`**

   Return the string left justified in a string of length *width*. Padding is
   done using the specified *fillchar* (default is an ASCII space). The
   original string is returned if *width* is less than or equal to `len(s)`.

   For example:

```python
>>> 'Python'.ljust(10)
'Python    '
>>> 'Python'.ljust(10, '.')
'Python....'
>>> 'Monty Python'.ljust(10, '.')
'Monty Python'
```

   See also `rjust`.

**`str.lower()`**

   Return a copy of the string with all the cased characters [4]_ converted to
   lowercase. For example:

```python
>>> 'Lower Method Example'.lower()
'lower method example'
```

   Note that `s.lower().islower()` might be `False` if `s`
   contains uncased characters or if the Unicode category of the resulting
   character(s) is not "Lu" (Letter, uppercase), but for instance "Lt" (Letter,
   titlecase).

   For example, see the word "Python" written in Punjabi:

```python
>>> 'ازگر'.lower().islower()
False
```

   The lowercasing algorithm used is [described in section 3.13.2 'Default Case
   Conversion' of the Unicode Standard](https://www.unicode.org/versions/Unicode18.0.0/core-spec/chapter-3/#G34078).

   See also `islower` and `upper`.

**`str.lstrip(chars=None, /)`**

   Return a copy of the string with leading characters removed.  The *chars*
   argument is a string specifying the set of characters to be removed.  If omitted
   or `None`, the *chars* argument defaults to removing whitespace, that is
   characters for which `str.isspace` is true.  The *chars*
   argument is not a prefix; rather, all combinations of its values are stripped:

```python
>>> '   spacious   '.lstrip()
'spacious   '
>>> 'www.example.com'.lstrip('cmowz.')
'example.com'
```

   See `str.removeprefix` for a method that will remove a single prefix
   string rather than all of a set of characters.  For example:

```python
>>> 'Arthur: three!'.lstrip('Arthur: ')
'ee!'
>>> 'Arthur: three!'.removeprefix('Arthur: ')
'three!'
```

**`str.maketrans(dict, /)`**

                  str.maketrans(from, to, remove='', /)

   This static method returns a translation table usable for `str.translate`.

   If there is only one argument, it must be a dictionary mapping Unicode
   ordinals (integers) or characters (strings of length 1) to Unicode ordinals,
   strings (of arbitrary lengths) or `None`.  Character keys will then be
   converted to ordinals.

   If there are two arguments, they must be strings of equal length, and in the
   resulting dictionary, each character in *from* will be mapped to the character at
   the same position in *to*.  If there is a third argument, it must be a string,
   whose characters will be mapped to `None` in the result.

   Changed in version 3.15

      *dict* can now be a `frozendict`.

**`str.partition(sep, /)`**

   Split the string at the first occurrence of *sep*, and return a 3-tuple
   containing the part before the separator, the separator itself, and the part
   after the separator.  If the separator is not found, return a 3-tuple containing
   the string itself, followed by two empty strings.

   For example:

```python
>>> 'Monty Python'.partition(' ')
('Monty', ' ', 'Python')
>>> "Monty Python's Flying Circus".partition(' ')
('Monty', ' ', "Python's Flying Circus")
>>> 'Monty Python'.partition('-')
('Monty Python', '', '')
```

   See also `rpartition`.

**`str.removeprefix(prefix, /)`**

   If the string starts with the *prefix* string, return
   `string[len(prefix):]`. Otherwise, return a copy of the original
   string:

```python
>>> 'TestHook'.removeprefix('Test')
'Hook'
>>> 'BaseTestCase'.removeprefix('Test')
'BaseTestCase'
```

   New in version 3.9

   See also `removesuffix` and `startswith`.

**`str.removesuffix(suffix, /)`**

   If the string ends with the *suffix* string and that *suffix* is not empty,
   return `string[:-len(suffix)]`. Otherwise, return a copy of the
   original string:

```python
>>> 'MiscTests'.removesuffix('Tests')
'Misc'
>>> 'TmpDirMixin'.removesuffix('Tests')
'TmpDirMixin'
```

   New in version 3.9

   See also `removeprefix` and `endswith`.

**`str.replace(old, new, /, count=-1)`**

   Return a copy of the string with all occurrences of substring *old* replaced by
   *new*.  If *count* is given, only the first *count* occurrences are replaced.
   If *count* is not specified or `-1`, then all occurrences are replaced.
   For example:

```python
>>> 'spam, spam, spam'.replace('spam', 'eggs')
'eggs, eggs, eggs'
>>> 'spam, spam, spam'.replace('spam', 'eggs', 1)
'eggs, spam, spam'
```

   Changed in version 3.13
      *count* is now supported as a keyword argument.

**`str.rfind(sub[, start[, end]])`**

   Return the highest index in the string where substring *sub* is found, such
   that *sub* is contained within `s[start:end]`.  Optional arguments *start*
   and *end* are interpreted as in slice notation.  Return `-1` on failure.
   For example:

```python
>>> 'spam, spam, spam'.rfind('sp')
12
>>> 'spam, spam, spam'.rfind('sp', 0, 10)
6
```

   See also `find` and `rindex`.

**`str.rindex(sub[, start[, end]])`**

   Like `rfind` but raises `ValueError` when the substring *sub* is not
   found.
   For example:

```python
>>> 'spam, spam, spam'.rindex('spam')
12
>>> 'spam, spam, spam'.rindex('eggs')
Traceback (most recent call last):
  File "<stdin-0>", line 1, in <module>
    'spam, spam, spam'.rindex('eggs')
    ~~~~~~~~~~~~~~~~~~~~~~~~~^^^^^^^^
ValueError: substring not found
```

   See also `index` and `find`.

**`str.rjust(width, fillchar=' ', /)`**

   Return the string right justified in a string of length *width*. Padding is
   done using the specified *fillchar* (default is an ASCII space). The
   original string is returned if *width* is less than or equal to `len(s)`.

   For example:

```python
>>> 'Python'.rjust(10)
'    Python'
>>> 'Python'.rjust(10, '.')
'....Python'
>>> 'Monty Python'.rjust(10, '.')
'Monty Python'
```

   See also `ljust` and `zfill`.

**`str.rpartition(sep, /)`**

   Split the string at the last occurrence of *sep*, and return a 3-tuple
   containing the part before the separator, the separator itself, and the part
   after the separator.  If the separator is not found, return a 3-tuple containing
   two empty strings, followed by the string itself.

   For example:

```python
>>> 'Monty Python'.rpartition(' ')
('Monty', ' ', 'Python')
>>> "Monty Python's Flying Circus".rpartition(' ')
("Monty Python's Flying", ' ', 'Circus')
>>> 'Monty Python'.rpartition('-')
('', '', 'Monty Python')
```

   See also `partition`.

**`str.rsplit(sep=None, maxsplit=-1)`**

   Return a list of the words in the string, using *sep* as the delimiter string.
   If *maxsplit* is given, at most *maxsplit* splits are done, the *rightmost*
   ones.  If *sep* is not specified or `None`, any
   `whitespace` string is a
   separator.  Except for splitting from the right, `rsplit` behaves like
   `split` which is described in detail below.

**`str.rstrip(chars=None, /)`**

   Return a copy of the string with trailing characters removed.  The *chars*
   argument is a string specifying the set of characters to be removed.  If omitted
   or `None`, the *chars* argument defaults to removing whitespace, that is
   characters for which `str.isspace` is true.  The *chars*
   argument is not a suffix; rather, all combinations of its values are stripped.
   For example:

```python
>>> '   spacious   '.rstrip()
'   spacious'
>>> 'mississippi'.rstrip('ipz')
'mississ'
```

   See `removesuffix` for a method that will remove a single suffix
   string rather than all of a set of characters.  For example:

```python
>>> 'Monty Python'.rstrip(' Python')
'M'
>>> 'Monty Python'.removesuffix(' Python')
'Monty'
```

   See also `strip`.

**`str.split(sep=None, maxsplit=-1)`**

   Return a list of the words in the string, using *sep* as the delimiter
   string.  If *maxsplit* is given, at most *maxsplit* splits are done (thus,
   the list will have at most `maxsplit+1` elements).  If *maxsplit* is not
   specified or `-1`, then there is no limit on the number of splits
   (all possible splits are made).

   If *sep* is given, consecutive delimiters are not grouped together and are
   deemed to delimit empty strings (for example, `'1,,2'.split(',')` returns
   `['1', '', '2']`).  The *sep* argument may consist of multiple characters
   as a single delimiter (to split with multiple delimiters, use
   `re.split`). Splitting an empty string with a specified separator
   returns `['']`.

   For example:

```python
>>> '1,2,3'.split(',')
['1', '2', '3']
>>> '1,2,3'.split(',', maxsplit=1)
['1', '2,3']
>>> '1,2,,3,'.split(',')
['1', '2', '', '3', '']
>>> '1<>2<>3<4'.split('<>')
['1', '2', '3<4']
```

   If *sep* is not specified or is `None`, a different splitting algorithm is
   applied: runs of consecutive `whitespace` are regarded
   as a single separator,
   and the result will contain no empty strings at the start or end if the
   string has leading or trailing whitespace.  Consequently, splitting an empty
   string or a string consisting of just whitespace with a `None` separator
   returns `[]`.

   For example:

```python
>>> '1 2 3'.split()
['1', '2', '3']
>>> '1 2 3'.split(maxsplit=1)
['1', '2 3']
>>> '   1   2   3   '.split()
['1', '2', '3']
```

   If *sep* is not specified or is `None` and  *maxsplit* is `0`, only
   leading runs of consecutive whitespace are considered.

   For example:

```python
>>> "".split(None, 0)
[]
>>> "   ".split(None, 0)
[]
>>> "   foo   ".split(maxsplit=0)
['foo   ']
```

   See also `join` and `rsplit`.

**`str.splitlines(keepends=False)`**

   Return a list of the lines in the string, breaking at line boundaries.  Line
   breaks are not included in the resulting list unless *keepends* is given and
   true.

   This method splits on the following line boundaries.  In particular, the
   boundaries are a superset of `universal newlines`.

   +-----------------------+-----------------------------+
   | Representation        | Description                 |
   +=======================+=============================+
   | `\n`                | Line Feed                   |
   +-----------------------+-----------------------------+
   | `\r`                | Carriage Return             |
   +-----------------------+-----------------------------+
   | `\r\n`              | Carriage Return + Line Feed |
   +-----------------------+-----------------------------+
   | `\v` or `\x0b`    | Line Tabulation             |
   +-----------------------+-----------------------------+
   | `\f` or `\x0c`    | Form Feed                   |
   +-----------------------+-----------------------------+
   | `\x1c`              | File Separator              |
   +-----------------------+-----------------------------+
   | `\x1d`              | Group Separator             |
   +-----------------------+-----------------------------+
   | `\x1e`              | Record Separator            |
   +-----------------------+-----------------------------+
   | `\x85`              | Next Line (C1 Control Code) |
   +-----------------------+-----------------------------+
   | `\u2028`            | Line Separator              |
   +-----------------------+-----------------------------+
   | `\u2029`            | Paragraph Separator         |
   +-----------------------+-----------------------------+

   Changed in version 3.2

      `\v` and `\f` added to list of line boundaries.

   For example:

```python
>>> 'ab c\n\nde fg\rkl\r\n'.splitlines()
['ab c', '', 'de fg', 'kl']
>>> 'ab c\n\nde fg\rkl\r\n'.splitlines(keepends=True)
['ab c\n', '\n', 'de fg\r', 'kl\r\n']
```

   Unlike `str.split` when a delimiter string *sep* is given, this
   method returns an empty list for the empty string, and a terminal line
   break does not result in an extra line:

```python
>>> "".splitlines()
[]
>>> "One line\n".splitlines()
['One line']
```

   For comparison, `split('\n')` gives:

```python
>>> ''.split('\n')
['']
>>> 'Two lines\n'.split('\n')
['Two lines', '']
```

**`str.startswith(prefix[, start[, end]])`**

   Return `True` if string starts with the *prefix*, otherwise return `False`.
   *prefix* can also be a tuple of prefixes to look for.  With optional *start*,
   test string beginning at that position.  With optional *end*, stop comparing
   string at that position.

   For example:

```python
>>> 'Python'.startswith('Py')
True
>>> 'a tuple of prefixes'.startswith(('at', 'a'))
True
>>> 'Python is amazing'.startswith('is', 7)
True
```

   See also `endswith` and `removeprefix`.

**`str.strip(chars=None, /)`**

   Return a copy of the string with the leading and trailing characters removed.
   The *chars* argument is a string specifying the set of characters to be removed.
   If omitted or `None`, the *chars* argument defaults to removing whitespace,
   that is characters for which `str.isspace` is true.  The *chars* argument
   is not a prefix or suffix; rather, all combinations of its values are stripped.

   For example:

```python
>>> '   spacious   '.strip()
'spacious'
>>> 'www.example.com'.strip('cmowz.')
'example'
```

   The outermost leading and trailing *chars* argument values are stripped
   from the string. Characters are removed from the leading end until
   reaching a string character that is not contained in the set of
   characters in *chars*. A similar action takes place on the trailing end.

   For example:

```python
>>> comment_string = '#....... Section 3.2.1 Issue #32 .......'
>>> comment_string.strip('.#! ')
'Section 3.2.1 Issue #32'
```

   See also `rstrip`.

**`str.swapcase()`**

   Return a copy of the string with uppercase characters converted to lowercase and
   vice versa. For example:

```python
>>> 'Hello World'.swapcase()
'hELLO wORLD'
```

   Note that it is not necessarily true that `s.swapcase().swapcase() == s`.
   For example:

```python
>>> 'straße'.swapcase().swapcase()
'strasse'
```

   See also `str.lower` and `str.upper`.

**`str.title()`**

   Return a titlecased version of the string where words start with an uppercase
   character and the remaining characters are lowercase.

   For example:

```python
>>> 'Hello world'.title()
'Hello World'
```

   The algorithm uses a simple language-independent definition of a word as
   groups of consecutive letters.  The definition works in many contexts but
   it means that apostrophes in contractions and possessives form word
   boundaries, which may not be the desired result:

```python
>>> "they're bill's friends from the UK".title()
"They'Re Bill'S Friends From The Uk"
```

   The `string.capwords` function does not have this problem, as it
   splits words on spaces only.

   Alternatively, a workaround for apostrophes can be constructed using regular
   expressions:

```python
>>> import re
>>> def titlecase(s):
...     return re.sub(r"[A-Za-z]+('[A-Za-z]+)?",
...                   lambda mo: mo.group(0).capitalize(),
...                   s)
...
>>> titlecase("they're bill's friends.")
"They're Bill's Friends."
```

   See also `istitle` and `capitalize`.

**`str.translate(table, /)`**

   Return a copy of the string in which each character has been mapped through
   the given translation table.  The table must be an object that implements
   indexing via `object.__getitem__`, typically a `mapping` or
   `sequence`.  When indexed by a Unicode ordinal (an integer), the
   table object can do any of the following: return a Unicode ordinal or a
   string, to map the character to one or more other characters; return
   `None`, to delete the character from the return string; or raise a
   `LookupError` exception, to map the character to itself.

   You can use `str.maketrans` to create a translation map from
   character-to-character mappings in different formats.

   The following example uses a mapping to replace `'a'` with `'X'`,
   `'b'` with `'Y'`, and delete `'c'`:

```python
>>> 'abc123'.translate({ord('a'): 'X', ord('b'): 'Y', ord('c'): None})
'XY123'
```

   See also the `codecs` module for a more flexible approach to custom
   character mappings.

**`str.upper()`**

   Return a copy of the string with all the cased characters [4]_ converted to
   uppercase.

   For example:

```python
>>> 'Upper Method Example'.upper()
'UPPER METHOD EXAMPLE'
```

   Note that `s.upper().isupper()` might be `False` if `s`
   contains no cased characters or if the Unicode category of the resulting
   character(s) is not "Lu" (Letter, uppercase), but for instance "Lt" (Letter,
   titlecase).

   For example, see the word "Python" written in Punjabi:

```python
>>> 'ازگر'.upper().isupper()
False
```

   The uppercasing algorithm used is [described in section 3.13.2 'Default Case
   Conversion' of the Unicode Standard](https://www.unicode.org/versions/Unicode18.0.0/core-spec/chapter-3/#G34078).

   See also `isupper` and `lower`.

**`str.zfill(width, /)`**

   Return a copy of the string left filled with ASCII `'0'` digits to
   make a string of length *width*. A leading sign prefix (`'+'`/`'-'`)
   is handled by inserting the padding *after* the sign character rather
   than before. The original string is returned if *width* is less than
   or equal to `len(s)`.

   For example:

```python
>>> "42".zfill(5)
'00042'
>>> "-42".zfill(5)
'-0042'
```

   See also `rjust`.

### Formatted String Literals (f-strings)

New in version 3.6
Changed in version 3.7
   The `await` and `async for` can be used in expressions
   within f-strings.
Changed in version 3.8
   Added the debug specifier (`=`)
Changed in version 3.12
   Many restrictions on expressions within f-strings have been removed.
   Notably, nested strings, comments, and backslashes are now permitted.

An `f-string` (formally a `formatted string literal`) is
a string literal that is prefixed with `f` or `F`.
This type of string literal allows embedding the results of arbitrary Python
expressions within *replacement fields*, which are delimited by curly
brackets (`{}`).
Each replacement field must contain an expression, optionally followed by:

* a *debug specifier* -- an equal sign (`=`);
* a *conversion specifier* -- `s`, `r` or `a`; and/or
* a *format specifier* prefixed with a colon (`:`).

See the `Lexical Analysis section on f-strings` for details
on the syntax of these fields.

#### Debug specifier

New in version 3.8

If a debug specifier -- an equal sign (`=`) -- appears after the replacement
field expression, the resulting f-string will contain the expression's source,
the equal sign, and the value of the expression.
This is often useful for debugging:

```python
>>> number = 14.3
>>> f'{number=}'
'number=14.3'
```

Whitespace before, inside and after the expression, as well as whitespace
after the equal sign, is significant --- it is retained in the result:

```python
>>> f'{ number  -  4  = }'
' number  -  4  = 10.3'
```

#### Conversion specifier

By default, the value of a replacement field expression is converted to
a string using `str`:

```python
>>> from fractions import Fraction
>>> one_third = Fraction(1, 3)
>>> f'{one_third}'
'1/3'
```

When a debug specifier but no format specifier is used, the default conversion
instead uses `repr`:

```python
>>> f'{one_third = }'
'one_third = Fraction(1, 3)'
```

The conversion can be specified explicitly using one of these specifiers:

* `s` for `str`
* `r` for `repr`
* `a` for `ascii`

For example:

```python
>>> str(one_third)
'1/3'
>>> repr(one_third)
'Fraction(1, 3)'

>>> f'{one_third!s} is {one_third!r}'
'1/3 is Fraction(1, 3)'

>>> string = "¡kočka 😸!"
>>> ascii(string)
"'\\xa1ko\\u010dka \\U0001f638!'"

>>> f'{string = !a}'
"string = '\\xa1ko\\u010dka \\U0001f638!'"
```

#### Format specifier

After the expression has been evaluated, and possibly converted using an
explicit conversion specifier, it is formatted using the `format` function.
If the replacement field includes a *format specifier* introduced by a colon
(`:`), the specifier is passed to `format` as the second argument.
The result of `format` is then used as the final value for the
replacement field. For example:

```python
>>> from fractions import Fraction
>>> one_third = Fraction(1, 3)
>>> f'{one_third:.6f}'
'0.333333'
>>> f'{one_third:_^+10}'
'___+1/3___'
>>> f'{one_third!r:_^20}'
'___Fraction(1, 3)___'
>>> f'{one_third = :~>10}~'
'one_third = ~~~~~~~1/3~'
```

### Template String Literals (t-strings)

A `t-string` (formally a `template string literal`) is
a string literal that is prefixed with `t` or `T`.

These strings follow the same syntax and evaluation rules as
`formatted string literals`,
with the following differences:

* Rather than evaluating to a `str` object, template string literals evaluate
  to a `string.templatelib.Template` object.

* The `format` protocol is not used.
  Instead, the format specifier and conversions (if any) are passed to
  a new `string.templatelib.Interpolation` object that is created
  for each evaluated expression.
  It is up to code that processes the resulting `string.templatelib.Template`
  object to decide how to handle format specifiers and conversions.

* Format specifiers containing nested replacement fields are evaluated eagerly,
  prior to being passed to the `string.templatelib.Interpolation` object.
  For instance, an interpolation of the form `{amount:.{precision}f}` will
  evaluate the inner expression `{precision}` to determine the value of the
  `format_spec` attribute.
  If `precision` were to be `2`, the resulting format specifier
  would be `'.2f'`.

* When the equals sign `'='` is provided in an interpolation expression,
  the text of the expression is appended to the literal string that precedes
  the relevant interpolation.
  This includes the equals sign and any surrounding whitespace.
  The `Interpolation` instance for the expression will be created as
  normal, except that `string.templatelib.Interpolation.conversion` will
  be set to '`r`' (`repr`) by default.
  If an explicit conversion or format specifier is provided,
  this will override the default behaviour.

### `printf`-style String Formatting

**Note:**

   The formatting operations described here exhibit a variety of quirks that
   lead to a number of common errors (such as failing to display tuples and
   dictionaries correctly).

   Using `formatted string literals`, the `str.format`
   interface, or `string.Template` may help avoid these errors.
   Each of these alternatives provides their own trade-offs and benefits of
   simplicity, flexibility, and/or extensibility.

String objects have one unique built-in operation: the `%` operator (modulo).
This is also known as the string *formatting* or *interpolation* operator.
Given `format % values` (where *format* is a string), `%` conversion
specifications in *format* are replaced with zero or more elements of *values*.
The effect is similar to using the `sprintf` function in the C language.
For example:

```python
>>> print('%s has %d quote types.' % ('Python', 2))
Python has 2 quote types.
```

If *format* requires a single argument, *values* may be a single non-tuple
object. [5]_  Otherwise, *values* must be a tuple with exactly the number of
items specified by the format string, or a single mapping object (for example, a
dictionary).

A conversion specifier contains two or more characters and has the following
components, which must occur in this order:

#. The `'%'` character, which marks the start of the specifier.

#. Mapping key (optional), consisting of a parenthesised sequence of characters
   (for example, `(somename)`).

#. Conversion flags (optional), which affect the result of some conversion
   types.

#. Minimum field width (optional).  If specified as an `'*'` (asterisk), the
   actual width is read from the next element of the tuple in *values*, and the
   object to convert comes after the minimum field width and optional precision.

#. Precision (optional), given as a `'.'` (dot) followed by the precision.  If
   specified as `'*'` (an asterisk), the actual precision is read from the next
   element of the tuple in *values*, and the value to convert comes after the
   precision.

#. Length modifier (optional).

#. Conversion type.

When the right argument is a dictionary (or other mapping type), then the
formats in the string *must* include a parenthesised mapping key into that
dictionary inserted immediately after the `'%'` character. The mapping key
selects the value to be formatted from the mapping.  For example:

   >>> print('%(language)s has %(number)03d quote types.' %
   ...       {'language': "Python", "number": 2})
   Python has 002 quote types.

In this case no `*` specifiers may occur in a format (since they require a
sequential parameter list).

The conversion flag characters are:

+---------+---------------------------------------------------------------------+
| Flag    | Meaning                                                             |
+=========+=====================================================================+
| `'#'` | The value conversion will use the "alternate form" (where defined   |
|         | below).                                                             |
+---------+---------------------------------------------------------------------+
| `'0'` | The conversion will be zero padded for numeric values.              |
+---------+---------------------------------------------------------------------+
| `'-'` | The converted value is left adjusted (overrides the `'0'`         |
|         | conversion if both are given).                                      |
+---------+---------------------------------------------------------------------+
| `' '` | (a space) A blank should be left before a positive number (or empty |
|         | string) produced by a signed conversion.                            |
+---------+---------------------------------------------------------------------+
| `'+'` | A sign character (`'+'` or `'-'`) will precede the conversion   |
|         | (overrides a "space" flag).                                         |
+---------+---------------------------------------------------------------------+

A length modifier (`h`, `l`, or `L`) may be present, but is ignored as it
is not necessary for Python -- so e.g. `%ld` is identical to `%d`.

The conversion types are:

+------------+-----------------------------------------------------+-------+
| Conversion | Meaning                                             | Notes |
+============+=====================================================+=======+
| `'d'`    | Signed integer decimal.                             |       |
+------------+-----------------------------------------------------+-------+
| `'i'`    | Signed integer decimal.                             |       |
+------------+-----------------------------------------------------+-------+
| `'o'`    | Signed octal value.                                 | \(1)  |
+------------+-----------------------------------------------------+-------+
| `'u'`    | Obsolete type -- it is identical to `'d'`.        | \(6)  |
+------------+-----------------------------------------------------+-------+
| `'x'`    | Signed hexadecimal (lowercase).                     | \(2)  |
+------------+-----------------------------------------------------+-------+
| `'X'`    | Signed hexadecimal (uppercase).                     | \(2)  |
+------------+-----------------------------------------------------+-------+
| `'e'`    | Floating-point exponential format (lowercase).      | \(3)  |
+------------+-----------------------------------------------------+-------+
| `'E'`    | Floating-point exponential format (uppercase).      | \(3)  |
+------------+-----------------------------------------------------+-------+
| `'f'`    | Floating-point decimal format.                      | \(3)  |
+------------+-----------------------------------------------------+-------+
| `'F'`    | Floating-point decimal format.                      | \(3)  |
+------------+-----------------------------------------------------+-------+
| `'g'`    | Floating-point format. Uses lowercase exponential   | \(4)  |
|            | format if exponent is less than -4 or not less than |       |
|            | precision, decimal format otherwise.                |       |
+------------+-----------------------------------------------------+-------+
| `'G'`    | Floating-point format. Uses uppercase exponential   | \(4)  |
|            | format if exponent is less than -4 or not less than |       |
|            | precision, decimal format otherwise.                |       |
+------------+-----------------------------------------------------+-------+
| `'c'`    | Single character (accepts integer or single         |       |
|            | character string).                                  |       |
+------------+-----------------------------------------------------+-------+
| `'r'`    | String (converts any Python object using            | \(5)  |
|            | `repr`).                                      |       |
+------------+-----------------------------------------------------+-------+
| `'s'`    | String (converts any Python object using            | \(5)  |
|            | `str`).                                       |       |
+------------+-----------------------------------------------------+-------+
| `'a'`    | String (converts any Python object using            | \(5)  |
|            | `ascii`).                                     |       |
+------------+-----------------------------------------------------+-------+
| `'%'`    | No argument is converted, results in a `'%'`      |       |
|            | character in the result.                            |       |
+------------+-----------------------------------------------------+-------+

For floating-point formats, the result should be correctly rounded to the
specified precision.  The rounding mode matches that of the `round` builtin.

Notes:

(1)
   The alternate form causes a leading octal specifier (`'0o'`) to be
   inserted before the first digit.

(2)
   The alternate form causes a leading `'0x'` or `'0X'` (depending on whether
   the `'x'` or `'X'` format was used) to be inserted before the first digit.

(3)
   The alternate form causes the result to always contain a decimal point, even if
   no digits follow it.

   The precision determines the number of digits after the decimal point and
   defaults to 6.

(4)
   The alternate form causes the result to always contain a decimal point, and
   trailing zeroes are not removed as they would otherwise be.

   The precision determines the number of significant digits before and after the
   decimal point and defaults to 6.

(5)
   If precision is `N`, the output is truncated to `N` characters.

(6)
   See `237`.

Since Python strings have an explicit length, `%s` conversions do not assume
that `'\0'` is the end of the string.

Changed in version 3.1
   `%f` conversions for numbers whose absolute value is over 1e50 are no
   longer replaced by `%g` conversions.

---
Source: Python documentation, https://docs.python.org/3/builtins/stdtypes.html. Licence: PSF License 2, examples 0BSD.
