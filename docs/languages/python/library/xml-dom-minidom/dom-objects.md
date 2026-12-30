# xml.dom.minidom --- Minimal DOM implementation: DOM Objects

The definition of the DOM API for Python is given as part of the `xml.dom`
module documentation.  This section lists the differences between the API and
`xml.dom.minidom`.

**`Node.unlink()`**

   Break internal references within the DOM so that it will be garbage collected on
   versions of Python without cyclic GC.  Even when cyclic GC is available, using
   this can make large amounts of memory available sooner, so calling this on DOM
   objects as soon as they are no longer needed is good practice.  This only needs
   to be called on the `Document` object, but may be called on child nodes
   to discard children of that node.

   You can avoid calling this method explicitly by using the `with`
   statement. The following code will automatically unlink *dom* when the
   `with` block is exited:

```python
with xml.dom.minidom.parse(datasource) as dom:
    ... # Work with dom.
```

**`Node.writexml(writer, indent="", addindent="", newl="", \`**

                          encoding=None, standalone=None)

   Write XML to the writer object.  The writer receives texts but not bytes as input,
   it should have a `write` method which matches that of the file object
   interface.  The *indent* parameter is the indentation of the current node.
   The *addindent* parameter is the incremental indentation to use for subnodes
   of the current one.  The *newl* parameter specifies the string to use to
   terminate newlines.

   For the `Document` node, an additional keyword argument *encoding* can
   be used to specify the encoding field of the XML header.

   Similarly, explicitly stating the *standalone* argument causes the
   standalone document declarations to be added to the prologue of the XML
   document.
   If the value is set to `True`, `standalone="yes"` is added,
   otherwise it is set to `"no"`.
   Not stating the argument will omit the declaration from the document.

   `ValueError` is raised if the content of the node cannot be
   represented in XML,
   for example if a comment contains `--` (double hyphen)
   or a CDATA section contains `]]>`.
   The characters are not checked:
   the text, the attribute values and the content of comments,
   processing instructions and CDATA sections are written as is.
   If they can contain characters which are not allowed in XML,
   check them with `xml.is_valid_text` before serialization.

   Changed in version 3.8
      The `writexml` method now preserves the attribute order specified
      by the user.

   Changed in version 3.9
      The *standalone* parameter was added.

   Changed in version 3.16
      Namespace declarations missing for the serialized element
      and its attributes are now written.
      It now works for `DocumentFragment` nodes.

**`Node.toxml(encoding=None, standalone=None)`**

   Return a string or byte string containing the XML represented by
   the DOM node.

   With an explicit *encoding* [1]_ argument, the result is a byte
   string in the specified encoding.
   With no *encoding* argument, the result is a Unicode string, and the
   XML declaration in the resulting string does not specify an
   encoding. Encoding this string in an encoding other than UTF-8 is
   likely incorrect, since UTF-8 is the default encoding of XML.

   The *standalone* argument behaves exactly as in `writexml`.

   Changed in version 3.8
      The `toxml` method now preserves the attribute order specified
      by the user.

   Changed in version 3.9
      The *standalone* parameter was added.

   Changed in version 3.16
      It now works for `DocumentFragment` nodes.

**`Node.toprettyxml(indent="\t", newl="\n", encoding=None, \`**

                             standalone=None)

   Return a pretty-printed version of the document. *indent* specifies the
   indentation string and defaults to a tabulator; *newl* specifies the string
   emitted at the end of each line and defaults to `\n`.

   The *encoding* argument behaves like the corresponding argument of
   `toxml`.

   The *standalone* argument behaves exactly as in `writexml`.

   No indentation is added inside an element
   which is marked with `xml:space="preserve"`,
   which is declared in the DTD as not having element content,
   or, in absence of such declaration, which contains text,
   because this would change its content.

   Changed in version 3.8
      The `toprettyxml` method now preserves the attribute order specified
      by the user.

   Changed in version 3.9
      The *standalone* parameter was added.

   Changed in version 3.16
      Whitespace is no longer added inside an element with mixed content
      or marked with `xml:space="preserve"`.
      It now works for `DocumentFragment` nodes.

---
Source: Python documentation, https://docs.python.org/3/library/xml.dom.minidom.html. Licence: PSF License 2, examples 0BSD.
