# csv --- CSV file reading and writing: Reader objects

Reader objects (`DictReader` instances and objects returned by the
`reader` function) have the following public methods:

**`csvreader.__next__()`**

   Return the next row of the reader's iterable object as a list (if the object
   was returned from `reader`) or a dict (if it is a `DictReader`
   instance), parsed according to the current `Dialect`.  Usually you
   should call this as `next(reader)`.

Reader objects have the following public attributes:

**`csvreader.dialect`**

   A read-only description of the dialect in use by the parser.

**`csvreader.line_num`**

   The number of lines read from the source iterator. This is not the same as the
   number of records returned, as records can span multiple lines.

DictReader objects have the following public attribute:

**`DictReader.fieldnames`**

   If not passed as a parameter when creating the object, this attribute is
   initialized upon first access or when the first record is read from the
   file.

---
Source: Python documentation, https://docs.python.org/3/library/csv.html. Licence: PSF License 2, examples 0BSD.
