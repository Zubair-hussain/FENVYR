# csv --- CSV file reading and writing: Examples

The simplest example of reading a CSV file:

```python
import csv
with open('some.csv', newline='') as f:
    reader = csv.reader(f)
    for row in reader:
        print(row)
```

Reading a file with an alternate format:

```python
import csv
with open('passwd', newline='') as f:
    reader = csv.reader(f, delimiter=':', quoting=csv.QUOTE_NONE)
    for row in reader:
        print(row)
```

The corresponding simplest possible writing example is:

```python
import csv
with open('some.csv', 'w', newline='') as f:
    writer = csv.writer(f)
    writer.writerows(someiterable)
```

Since `open` is used to open a CSV file for reading, the file
will by default be decoded into Unicode using UTF-8.  To decode a file
using a different encoding, use the `encoding` argument of open:

```python
import csv
with open('some.csv', newline='', encoding='latin-1') as f:
    reader = csv.reader(f)
    for row in reader:
        print(row)
```

The same applies to writing in something other than the default
encoding: specify the encoding argument when opening the output file.

Registering a new dialect:

```python
import csv
csv.register_dialect('unixpwd', delimiter=':', quoting=csv.QUOTE_NONE)
with open('passwd', newline='') as f:
    reader = csv.reader(f, 'unixpwd')
```

A slightly more advanced use of the reader --- catching and reporting errors:

```python
import csv, sys
filename = 'some.csv'
with open(filename, newline='') as f:
    reader = csv.reader(f)
    try:
        for row in reader:
            print(row)
    except csv.Error as e:
        sys.exit(f'file {filename}, line {reader.line_num}: {e}')
```

And while the module doesn't directly support parsing strings, it can easily be
done:

```python
import csv
for row in csv.reader(['one,two,three']):
    print(row)
```

Converting each column to its own type when reading:

```python
import csv
from decimal import Decimal
types = [str, int, Decimal]
with open('prices.csv', newline='') as f:
    reader = csv.reader(f, quoting=csv.QUOTE_NONNUMERIC,
                        converter=lambda index, field: types[index](field))
    for row in reader:
        print(row)
```

Writing the third column with two decimal places:

```python
import csv
def formatter(index, value):
    return format(value, '.2f') if index == 2 else str(value)
with open('prices.csv', 'w', newline='') as f:
    writer = csv.writer(f, formatter=formatter)
    writer.writerows(someiterable)
```

---
Source: Python documentation, https://docs.python.org/3/library/csv.html. Licence: PSF License 2, examples 0BSD.
