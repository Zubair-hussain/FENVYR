# csv --- CSV file reading and writing: Module contents

The `csv` module defines the following functions:

**`reader(csvfile, /, dialect='excel', *, converter=None, **fmtparams)`**

   Return a `reader object` that will process
   lines from the given *csvfile*.  A csvfile must be an iterable of
   strings, each in the reader's defined csv format.
   A csvfile is most commonly a file-like object or list.
   If *csvfile* is a file object,
   it should be opened with `newline=''`. [1]_  An optional
   *dialect* parameter can be given which is used to define a set of parameters
   specific to a particular CSV dialect.  It may be an instance of a subclass of
   the `Dialect` class or one of the strings returned by the
   `list_dialects` function.  The other optional *fmtparams* keyword arguments
   can be given to override individual formatting parameters in the current
   dialect.  For full details about the dialect and formatting parameters, see
   section `csv-fmt-params`.

   Each row read from the csv file is returned as a list of strings.  No
   automatic data type conversion is performed unless the `QUOTE_NONNUMERIC` format
   option is specified,
   in which case unquoted fields are transformed with the optional *converter* argument,
   or into floats if it is not given.
   *converter* is called as `converter(index, field)`,
   where *index* is the 0-based position of the field in the row,
   so the conversion can depend on the column.

   A short usage example:

```python
>>> import csv
>>> with open('eggs.csv', newline='') as csvfile:
...     spamreader = csv.reader(csvfile, delimiter=' ', quotechar='|')
...     for row in spamreader:
...         print(', '.join(row))
Spam, Spam, Spam, Spam, Spam, Baked Beans
Spam, Lovely Spam, Wonderful Spam
```

   where `eggs.csv` contains:

```text
Spam Spam Spam Spam Spam |Baked Beans|
Spam |Lovely Spam| |Wonderful Spam|
```

   New in version 3.16
      The *converter* parameter.

**`writer(csvfile, /, dialect='excel', *, formatter=None, **fmtparams)`**

   Return a writer object responsible for converting the user's data into delimited
   strings on the given file-like object.  *csvfile* can be any object with a
   `io.TextIOBase.write` method.  If *csvfile* is a file object, it should be opened with
   `newline=''` [1]_.  An optional *dialect*
   parameter can be given which is used to define a set of parameters specific to a
   particular CSV dialect.  It may be an instance of a subclass of the
   `Dialect` class or one of the strings returned by the
   `list_dialects` function.  The other optional *fmtparams* keyword arguments
   can be given to override individual formatting parameters in the current
   dialect.  For full details about dialects and formatting parameters, see
   the `csv-fmt-params` section.

   To make it as easy as possible to interface with modules which implement the DB API,
   the value `None` is written as the empty string.
   While this isn't a reversible transformation,
   it makes it easier to dump SQL NULL data values to CSV files
   without preprocessing the data returned from a `cursor.fetch*` call.
   All other non-string data are stringified before being written
   with the optional *formatter* argument,
   or with `str` if it is not given.
   *formatter* is called as `formatter(index, value)`,
   where *index* is the 0-based position of the field in the row,
   so the formatting can depend on the column,
   and must return a string.
   Quoting is still determined by the original value.

   A short usage example:

```python
import csv
with open('eggs.csv', 'w', newline='') as csvfile:
    spamwriter = csv.writer(csvfile, delimiter=' ',
                            quotechar='|', quoting=csv.QUOTE_MINIMAL)
    spamwriter.writerow(['Spam'] * 5 + ['Baked Beans'])
    spamwriter.writerow(['Spam', 'Lovely Spam', 'Wonderful Spam'])
```

   which writes `eggs.csv` containing:

```text
Spam Spam Spam Spam Spam |Baked Beans|
Spam |Lovely Spam| |Wonderful Spam|
```

   New in version 3.16
      The *formatter* parameter.

**`register_dialect(name, /, dialect='excel', **fmtparams)`**

   Associate *dialect* with *name*.  *name* must be a string. The
   dialect can be specified either by passing a sub-class of `Dialect`, or
   by *fmtparams* keyword arguments, or both, with keyword arguments overriding
   parameters of the dialect. For full details about dialects and formatting
   parameters, see section `csv-fmt-params`.

**`unregister_dialect(name)`**

   Delete the dialect associated with *name* from the dialect registry.  An
   `Error` is raised if *name* is not a registered dialect name.

**`get_dialect(name)`**

   Return the dialect associated with *name*.  An `Error` is raised if
   *name* is not a registered dialect name.  This function returns an immutable
   `Dialect`.

**`list_dialects()`**

   Return the names of all registered dialects.

**`field_size_limit()`**

              field_size_limit(new_limit)

   Returns the current maximum field size allowed by the parser. If *new_limit* is
   given, this becomes the new limit.

The `csv` module defines the following classes:

**`DictReader(f, fieldnames=None, restkey=None, restval=None, \`**

                      dialect='excel', *args, **kwds)

   Create an object that operates like a regular reader but maps the
   information in each row to a `dict` whose keys are given by the
   optional *fieldnames* parameter.

   The *fieldnames* parameter is a `sequence`.  If *fieldnames* is
   omitted, the values in the first row of file *f* will be used as the
   fieldnames and will be omitted from the results. If
   *fieldnames* is provided, they will be used and the first row will be
   included in the results.  Regardless of how the fieldnames are determined,
   the dictionary preserves their original ordering.

   If a row has more fields than fieldnames, the remaining data is put in a
   list and stored with the fieldname specified by *restkey* (which defaults
   to `None`).  If a non-blank row has fewer fields than fieldnames, the
   missing values are filled-in with the value of *restval* (which defaults
   to `None`).

   All other optional or keyword arguments are passed to the underlying
   `reader` instance.

   If the argument passed to *fieldnames* is an iterator, it will be coerced to a `list`.

   Changed in version 3.6
      Returned rows are now of type `OrderedDict`.

   Changed in version 3.8
      Returned rows are now of type `dict`.

   A short usage example:

```python
>>> import csv
>>> with open('names.csv', newline='') as csvfile:
...     reader = csv.DictReader(csvfile)
...     for row in reader:
...         print(row['first_name'], row['last_name'])
...
Eric Idle
John Cleese

>>> print(row)
{'first_name': 'John', 'last_name': 'Cleese'}
```

   where `names.csv` contains:

```text
first_name,last_name
Eric,Idle
John,Cleese
```

**`DictWriter(f, fieldnames, restval='', extrasaction='raise', \`**

                      dialect='excel', *args, **kwds)

   Create an object which operates like a regular writer but maps dictionaries
   onto output rows.  The *fieldnames* parameter is a `sequence` of keys that identify the order in which values in the
   dictionary passed to the `csvwriter.writerow` method are written to file
   *f*.  The optional *restval* parameter specifies the value to be
   written if the dictionary is missing a key in *fieldnames*.  If the
   dictionary passed to the `csvwriter.writerow` method contains a key not found in
   *fieldnames*, the optional *extrasaction* parameter indicates what action to
   take.
   If it is set to `'raise'`, the default value, a `ValueError`
   is raised.
   If it is set to `'ignore'`, extra values in the dictionary are ignored.
   Any other optional or keyword arguments are passed to the underlying
   `writer` instance.

   Note that unlike the `DictReader` class, the *fieldnames* parameter
   of the `DictWriter` class is not optional.

   If the argument passed to *fieldnames* is an iterator, it will be coerced to a `list`.

   A short usage example:

```python
import csv

with open('names.csv', 'w', newline='') as csvfile:
    fieldnames = ['first_name', 'last_name']
    writer = csv.DictWriter(csvfile, fieldnames=fieldnames)

    writer.writeheader()
    writer.writerow({'first_name': 'Baked', 'last_name': 'Beans'})
    writer.writerow({'first_name': 'Lovely', 'last_name': 'Spam'})
    writer.writerow({'first_name': 'Wonderful', 'last_name': 'Spam'})
```

   which writes `names.csv` containing:

```text
first_name,last_name
Baked,Beans
Lovely,Spam
Wonderful,Spam
```

**`Dialect`**

   The `Dialect` class is a container class whose attributes contain
   information for how to handle doublequotes, whitespace, delimiters, etc.
   Due to the lack of a strict CSV specification, different applications
   produce subtly different CSV data.  `Dialect` instances define how
   `reader` and `writer` instances behave.

   All available `Dialect` names are returned by `list_dialects`,
   and they can be registered with specific `reader` and `writer`
   classes through their initializer (`__init__`) functions like this:

```python
import csv

with open('students.csv', 'w', newline='') as csvfile:
    writer = csv.writer(csvfile, dialect='unix')
```

**`excel()`**

   The `excel` class defines the usual properties of an Excel-generated CSV
   file.  It is registered with the dialect name `'excel'`.

**`excel_tab()`**

   The `excel_tab` class defines the usual properties of an Excel-generated
   TAB-delimited file.  It is registered with the dialect name `'excel-tab'`.

**`unix_dialect()`**

   The `unix_dialect` class defines the usual properties of a CSV file
   generated on UNIX systems, i.e. using `'\n'` as line terminator and quoting
   all fields.  It is registered with the dialect name `'unix'`.

   New in version 3.2

**`Sniffer(*, delimiters=None)`**

   The `Sniffer` class is used to deduce the format of a CSV file.

   If the optional *delimiters* parameter is given,
   it is interpreted as a string containing possible valid
   delimiter characters,
   used by both methods below.
   Its characters are also preferred, in the given order,
   if several combinations fit the sample equally well.

   Changed in version 3.16
      Added the *delimiters* parameter.

   The `Sniffer` class provides two methods:

   **`sniff(sample, delimiters=None)`**

      Analyze the given *sample* and return a `Dialect` subclass
      reflecting the parameters found.  If the optional *delimiters* parameter
      is given, it is interpreted as a string containing possible valid
      delimiter characters;
      it overrides the *delimiters* argument of the constructor.

      The dialect is deduced by parsing the sample with every plausible
      combination of parameters
      and choosing the combination which splits the sample into rows
      with the most consistent number of fields,
      so the returned dialect is consistent with how `reader`
      will parse the sample.
      Raise `Error` if no combination fits the sample,
      in particular if it is a single column,
      so there is no delimiter to find.

      If several combinations fit the sample equally well ---
      for example if both `','` and `';'` split every row consistently ---
      the delimiters listed in the `Sniffer.preferred` attribute
      are preferred, in that order,
      no matter how many times each of them occurs.
      If the *delimiters* argument was given to the constructor,
      its characters are preferred instead, in the given order.

      The *lineterminator* parameter is deduced separately,
      by a majority vote among the line endings of the sample.
      A tie is broken in the order `'\r\n'`, `'\n'`, `'\r'`,
      so a sample without a complete line gives `'\r\n'`.

      Changed in version 3.16
         The dialect is now deduced by trial parsing
         and the results may differ from those of earlier Python versions.
         The *escapechar* and *lineterminator* parameters can now be detected,
         and the requested *delimiters* are not restricted to ASCII.

   **`has_header(sample)`**

      Analyze the sample text (presumed to be in CSV format) and return
      `True` if the first row appears to be a series of column headers.
      Inspecting each column, one of two key criteria will be considered to
      estimate if the sample contains a header:

      - the second through n-th rows contain numeric values
      - the second through n-th rows contain strings where at least one value's
        length differs from that of the putative header of that column.

      Twenty-one rows after the header are sampled; if more than half of the
      columns + rows meet the criteria, `True` is returned.

   **Note:**

      This method is a rough heuristic and may produce both false positives and
      negatives.

   The `Sniffer` class has the following attribute:

   **`preferred`**

      The list of the delimiters preferred for breaking ties,
      in the order of preference.
      It can be modified.
      Its initial value is `[',', '\t', ';', ' ', ':']`.

An example for `Sniffer` use:

```python
with open('example.csv', newline='') as csvfile:
    dialect = csv.Sniffer().sniff(csvfile.read(1024))
    csvfile.seek(0)
    reader = csv.reader(csvfile, dialect)
    # ... process CSV file contents here ...
```

The `csv` module defines the following constants:

**`QUOTE_ALL`**

   Instructs `writer` objects to quote all fields.

**`QUOTE_MINIMAL`**

   Instructs `writer` objects to only quote those fields which contain
   special characters such as *delimiter*, *quotechar*, `'\r'`, `'\n'`
   or any of the characters in *lineterminator*.
   If *doublequote* is `False` and *escapechar* is set,
   the *quotechar* is escaped instead of causing the field to be quoted.

**`QUOTE_NONNUMERIC`**

   Instructs `writer` objects to quote all non-numeric fields.

   Instructs `reader` objects to convert all non-quoted fields to type `float`.

   **Note:**
      Some numeric types, such as `bool`, `fractions.Fraction`,
      or `enum.IntEnum`, have a string representation that cannot be
      converted to `float`.
      They cannot be read in the `QUOTE_NONNUMERIC` and
      `QUOTE_STRINGS` modes.

**`QUOTE_NONE`**

   Instructs `writer` objects to never quote fields.
   When the current *delimiter*, *quotechar*, *escapechar*, `'\r'`, `'\n'`
   or any of the characters in *lineterminator* occurs in output data
   it is preceded by the current *escapechar* character.
   If *escapechar* is not set, the writer will raise `Error` if
   any characters that require escaping are encountered.
   Set *quotechar* to `None` to prevent its escaping.

   Instructs `reader` objects to perform no special processing of quote characters.

**`QUOTE_NOTNULL`**

   Instructs `writer` objects to quote all fields which are not
   `None`.  This is similar to `QUOTE_ALL`, except that if a
   field value is `None` an empty (unquoted) string is written.

   Instructs `reader` objects to interpret an empty (unquoted) field
   as `None` and to otherwise behave as `QUOTE_ALL`.

   New in version 3.12

**`QUOTE_STRINGS`**

   Instructs `writer` objects to always place quotes around fields
   which are strings.  This is similar to `QUOTE_NONNUMERIC`, except that if a
   field value is `None` an empty (unquoted) string is written.

   Instructs `reader` objects to interpret an empty (unquoted) string as `None` and
   to otherwise behave as `QUOTE_NONNUMERIC`.

   New in version 3.12

The `csv` module defines the following exception:

**`Error`**

   Raised by any of the functions when an error is detected.

---
Source: Python documentation, https://docs.python.org/3/library/csv.html. Licence: PSF License 2, examples 0BSD.
