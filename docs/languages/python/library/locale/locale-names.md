# locale --- Internationalization services: Locale names

The format of the locale name is platform dependent, and the set of supported
locales can depend on the system configuration.

On Posix platforms, it usually has the format [1]_:

```python
: language ["_" territory] ["." charset] ["@" modifier]
```

where *language* is a two- or three-letter language code from ISO 639,
*territory* is a two-letter country or region code from ISO 3166,
*charset* is a locale encoding, and *modifier* is a script name,
a language subtag, a sort order identifier, or other locale modifier
(for example, "latin", "valencia", "stroke" and "euro").

On Windows, several formats are supported. [2]_ [3]_
A subset of IETF BCP 47 tags:

```python
: language ["-" script] ["-" territory] ["." charset]
: language ["-" script] "-" territory "-" modifier
```

where *language* and *territory* have the same meaning as in Posix,
*script* is a four-letter script code from ISO 15924,
and *modifier* is a language subtag, a sort order identifier
or custom modifier (for example, "valencia", "stroke" or "x-python").
Both hyphen (`'-'`) and underscore (`'_'`) separators are supported.
Only UTF-8 encoding is allowed for BCP 47 tags.

Windows also supports locale names in the format:

```python
: language ["_" territory] ["." charset]
```

where *language* and *territory* are full names, such as "English" and
"United States", and *charset* is either a code page number (for example, "1252")
or UTF-8.
Only the underscore separator is supported in this format.

The "C" locale is supported on all platforms.

---
Source: Python documentation, https://docs.python.org/3/library/locale.html. Licence: PSF License 2, examples 0BSD.
