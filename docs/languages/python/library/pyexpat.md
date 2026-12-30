# xml.parsers.expat --- Fast XML parsing using Expat

**`xml.parsers.expat`**

--------------

   Many of the attributes of the XMLParser objects are callbacks.  Since
   signature information must be presented, these are described using the method
   directive.  Since they are attributes which are set by client code, in-text
   references to these attributes should be marked using the :member: role.

**Note:**

   If you need to parse untrusted or unauthenticated data, see
   `xml-security`.

The `xml.parsers.expat` module is a Python interface to the Expat
non-validating XML parser. The module provides a single extension type,
`xmlparser`, that represents the current state of an XML parser.  After
an `xmlparser` object has been created, various attributes of the object
can be set to handler functions.  When an XML document is then fed to the
parser, the handler functions are called for the character data and markup in
the XML document.

This module uses the `pyexpat` module to provide access to the Expat
parser.  Direct use of the `pyexpat` module is deprecated.

This module provides the following exception, type object and data items:

**`ExpatError`**

   The exception raised when Expat reports an error.  See section
   `expaterror-objects` for more information on interpreting Expat errors.

**`error`**

   Alias for `ExpatError`.

**`XMLParserType`**

   The type of the return values from the `ParserCreate` function.

**`EXPAT_VERSION`**

   The version string of the Expat library loaded by the interpreter,
   like `'expat_2.8.4'`.

**`VERSION_INFO`**

   A named tuple containing the three components of the Expat library
   version that was used for building the module:
   *major*, *minor*, and *micro*.
   All values are integers.
   The components can also be accessed by name,
   so `xml.parsers.expat.VERSION_INFO[0]` is equivalent to
   `xml.parsers.expat.VERSION_INFO.major` and so on.
   This may be different from the Expat library actually used at runtime,
   which is available as `version_info`.

   New in version 3.16

**`version_info`**

   A named tuple containing the version of the Expat library
   loaded by the interpreter,
   with the same fields as `VERSION_INFO`.

   Changed in version 3.16
      It is now a named tuple.

**`features`**

   The list of the features with which the loaded Expat library
   was compiled, as `(name, value)` pairs.
   The value is only meaningful for features which have one,
   like `'XML_CONTEXT_BYTES'` or the default protection limits
   `'XML_BLAP_ACT_THRES'` and `'XML_AT_MAX_AMP'`;
   for other features, like `'XML_DTD'` and `'XML_NS'`,
   the value is `0` and only the presence of the name is significant.

The `xml.parsers.expat` module contains two functions:

**`ErrorString(errno)`**

   Returns an explanatory string for a given error number *errno*.

**`ParserCreate(encoding=None, namespace_separator=None, intern=None)`**

   Creates and returns a new `xmlparser` object.
   *encoding* [1]_, if specified, must be a string naming the encoding
   used by the XML data.
   If it is given it will override the implicit or explicit encoding
   of the document.

   **CPython detail:**

      Expat natively understands and processes UTF-8, UTF-16, UTF-16BE,
      UTF-16LE, ISO-8859-1, and US-ASCII.
      For other encodings (including aliases like Latin1 and ASCII) it
      falls back to Python.
      It supports most of 8-bit encodings and many multi-byte encodings
      like Shift_JIS, although only BMP characters (`U+0000-U+FFFF`)
      are supported with non-native encodings (this restriction is also
      applied to aliases like UTF8).
      These restrictions only apply if *encoding* is not given.

      Changed in version 3.16
         Added support for multi-byte encodings.

   Parsers created through `ParserCreate` are called "root" parsers,
   in the sense that they do not have any parent parser attached. Non-root
   parsers are created by `parser.ExternalEntityParserCreate`.

   Expat can optionally do XML namespace processing for you, enabled by providing a
   value for *namespace_separator*.  The value must be a one-character string; a
   `ValueError` will be raised if the string has an illegal length (`None`
   is considered the same as omission).  When namespace processing is enabled,
   element type names and attribute names that belong to a namespace will be
   expanded.  The element name passed to the element handlers
   `StartElementHandler` and `EndElementHandler` will be the
   concatenation of the namespace URI, the namespace separator character, and the
   local part of the name.  If the namespace separator is a zero byte (`chr(0)`)
   then the namespace URI and the local part will be concatenated without any
   separator.

   For example, if *namespace_separator* is set to a space character (`' '`) and
   the following document is parsed:

```xml
<?xml version="1.0"?>
<root xmlns    = "http://default-namespace.org/"
      xmlns:py = "http://www.python.org/ns/">
  <py:elem1 />
  <elem2 xmlns="" />
</root>
```

   `StartElementHandler` will receive the following strings for each
   element:

```python
http://default-namespace.org/ root
http://www.python.org/ns/ elem1
elem2
```

   *intern*, if given, must be a dictionary.
   It is used to intern the names of elements and attributes,
   and is available as the `xmlparser.intern` attribute.
   By default a new empty dictionary is created for every parser.

   Due to limitations in the `Expat` library used by `pyexpat`,
   the `xmlparser` instance returned can only be used to parse a single
   XML document.  Call `ParserCreate` for each document to provide unique
   parser instances.

**See also:**

   [The Expat XML Parser](http://www.libexpat.org/)
      Home page of the Expat project.

---
Source: Python documentation, https://docs.python.org/3/library/pyexpat.html. Licence: PSF License 2, examples 0BSD.
