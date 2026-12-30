# xml.sax.xmlreader --- Interface for XML parsers: The Attributes Interface

`Attributes` objects implement a portion of the `mapping protocol`, including the methods `collections.abc.Mapping.copy`,
`collections.abc.Mapping.get`, `object.__contains__`,
`collections.abc.Mapping.items`, `collections.abc.Mapping.keys`,
and `collections.abc.Mapping.values`.  The following methods
are also provided:

**`Attributes.getLength()`**

   Return the number of attributes.

**`Attributes.getNames()`**

   Return the names of the attributes.

**`Attributes.getType(name)`**

   Returns the type of the attribute *name*, which is normally `'CDATA'`.

**`Attributes.getValue(name)`**

   Return the value of attribute *name*.

---
Source: Python documentation, https://docs.python.org/3/library/xml.sax.reader.html. Licence: PSF License 2, examples 0BSD.
