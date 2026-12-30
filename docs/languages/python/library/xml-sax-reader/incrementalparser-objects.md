# xml.sax.xmlreader --- Interface for XML parsers: IncrementalParser Objects

Instances of `IncrementalParser` offer the following additional methods:

**`IncrementalParser.feed(data)`**

   Process a chunk of *data*.

**`IncrementalParser.close()`**

   Assume the end of the document. That will check well-formedness conditions that
   can be checked only at the end, invoke handlers, and may clean up resources
   allocated during parsing.

**`IncrementalParser.prepareParser(source)`**

   Prepare the parser for parsing *source*, an
   `InputSource` instance.
   It is called by `XMLReader.parse` before feeding the data.
   The parser implementation must override this method;
   the default implementation raises `NotImplementedError`.

**`IncrementalParser.reset()`**

   This method is called after close has been called to reset the parser so that it
   is ready to parse new documents. The results of calling parse or feed after
   close without calling reset are undefined.

---
Source: Python documentation, https://docs.python.org/3/library/xml.sax.reader.html. Licence: PSF License 2, examples 0BSD.
