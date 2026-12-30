# xml.sax.handler --- Base classes for SAX handlers: ErrorHandler Objects

Objects with this interface are used to receive error and warning information
from the `xml.sax.xmlreader.XMLReader`.  If you create an object that
implements this interface, then register the object with your
`xml.sax.xmlreader.XMLReader`, the parser
will call the methods in your object to report all warnings and errors. There
are three levels of errors available: warnings, (possibly) recoverable errors,
and unrecoverable errors.  All methods take a `xml.sax.SAXParseException` as the
only parameter.  Errors and warnings may be converted to an exception by raising
the passed-in exception object.

**`ErrorHandler.error(exception)`**

   Called when the parser encounters a recoverable error.  If this method does not
   raise an exception, parsing may continue, but further document information
   should not be expected by the application.  Allowing the parser to continue may
   allow additional errors to be discovered in the input document.

**`ErrorHandler.fatalError(exception)`**

   Called when the parser encounters an error it cannot recover from; parsing is
   expected to terminate when this method returns.

**`ErrorHandler.warning(exception)`**

   Called when the parser presents minor warning information to the application.
   Parsing is expected to continue when this method returns, and document
   information will continue to be passed to the application. Raising an exception
   in this method will cause parsing to end.

---
Source: Python documentation, https://docs.python.org/3/library/xml.sax.handler.html. Licence: PSF License 2, examples 0BSD.
