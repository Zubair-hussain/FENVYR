# xml.sax.xmlreader --- Interface for XML parsers: XMLReader Objects

The `XMLReader` interface supports the following methods:

**`XMLReader.parse(source)`**

   Process an input source, producing SAX events. The *source* object can be a
   system identifier (a string identifying the input source -- typically a file
   name or a URL), a `pathlib.Path` or `path-like`
   object, or an `InputSource` object. When
   `parse` returns, the input is completely processed, and the parser object
   can be discarded or reset.

   Changed in version 3.5
      Added support of character streams.

   Changed in version 3.8
      Added support of path-like objects.

**`XMLReader.getContentHandler()`**

   Return the current `xml.sax.handler.ContentHandler`.

**`XMLReader.setContentHandler(handler)`**

   Set the current `xml.sax.handler.ContentHandler`.  If no
   `xml.sax.handler.ContentHandler` is set, content events will be
   discarded.

**`XMLReader.getDTDHandler()`**

   Return the current `xml.sax.handler.DTDHandler`.

**`XMLReader.setDTDHandler(handler)`**

   Set the current `xml.sax.handler.DTDHandler`.  If no
   `xml.sax.handler.DTDHandler` is set, DTD
   events will be discarded.

**`XMLReader.getEntityResolver()`**

   Return the current `xml.sax.handler.EntityResolver`.

**`XMLReader.setEntityResolver(handler)`**

   Set the current `xml.sax.handler.EntityResolver`.  If no
   `xml.sax.handler.EntityResolver` is set,
   attempts to resolve an external entity will result in opening the system
   identifier for the entity, and fail if it is not available.

**`XMLReader.getErrorHandler()`**

   Return the current `xml.sax.handler.ErrorHandler`.

**`XMLReader.setErrorHandler(handler)`**

   Set the current error handler.  If no `xml.sax.handler.ErrorHandler`
   is set, errors will be raised as exceptions, and warnings will be printed.

**`XMLReader.setLocale(locale)`**

   Allow an application to set the locale for errors and warnings.

   SAX parsers are not required to provide localization for errors and warnings; if
   they cannot support the requested locale, however, they must raise a SAX
   exception.  Applications may request a locale change in the middle of a parse.

**`XMLReader.getFeature(featurename)`**

   Return the current setting for feature *featurename*.  If the feature is not
   recognized, `SAXNotRecognizedException` is raised. The well-known
   featurenames are listed in the module `xml.sax.handler`.

**`XMLReader.setFeature(featurename, value)`**

   Set the *featurename* to *value*. If the feature is not recognized,
   `SAXNotRecognizedException` is raised. If the feature or its setting is not
   supported by the parser, *SAXNotSupportedException* is raised.

**`XMLReader.getProperty(propertyname)`**

   Return the current setting for property *propertyname*. If the property is not
   recognized, a `SAXNotRecognizedException` is raised. The well-known
   propertynames are listed in the module `xml.sax.handler`.

**`XMLReader.setProperty(propertyname, value)`**

   Set the *propertyname* to *value*. If the property is not recognized,
   `SAXNotRecognizedException` is raised. If the property or its setting is
   not supported by the parser, *SAXNotSupportedException* is raised.

---
Source: Python documentation, https://docs.python.org/3/library/xml.sax.reader.html. Licence: PSF License 2, examples 0BSD.
