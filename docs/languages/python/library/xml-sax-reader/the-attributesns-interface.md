# xml.sax.xmlreader --- Interface for XML parsers: The AttributesNS Interface

This interface is a subtype of the `Attributes` interface (see section
`attributes-objects`).  All methods supported by that interface are also
available on `AttributesNS` objects.

The following methods are also available:

**`AttributesNS.getValueByQName(name)`**

   Return the value for a qualified name.

**`AttributesNS.getNameByQName(name)`**

   Return the `(namespace, localname)` pair for a qualified *name*.

**`AttributesNS.getQNameByName(name)`**

   Return the qualified name for a `(namespace, localname)` pair.

**`AttributesNS.getQNames()`**

   Return the qualified names of all attributes.

---
Source: Python documentation, https://docs.python.org/3/library/xml.sax.reader.html. Licence: PSF License 2, examples 0BSD.
