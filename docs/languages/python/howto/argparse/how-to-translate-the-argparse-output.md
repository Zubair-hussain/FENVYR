# Argparse tutorial: How to translate the argparse output

The output of the `argparse` module such as its help text and error
messages are all made translatable using the `gettext` module. This
allows applications to easily localize messages produced by
`argparse`. See also `i18n-howto`.

For instance, in this `argparse` output:

```shell-session
$ python prog.py --help
usage: prog.py [-h] [-v | -q] x y

calculate X to the power of Y

positional arguments:
  x              the base
  y              the exponent

options:
  -h, --help     show this help message and exit
  -v, --verbose
  -q, --quiet
```

The strings `usage:`, `positional arguments:`, `options:` and
`show this help message and exit` are all translatable.

In order to translate these strings, they must first be extracted
into a `.po` file. For example, using [Babel](https://babel.pocoo.org/),
run this command:

  pybabel extract -o messages.po /usr/lib/python\ version/argparse.py

This command will extract all translatable strings from the `argparse`
module and output them into a file named `messages.po`. This command assumes
that your Python installation is in `/usr/lib`.

You can find out the location of the `argparse` module on your system
using this script:

```python
import argparse
print(argparse.__file__)
```

Once the messages in the `.po` file are translated and the translations are
installed using `gettext`, `argparse` will be able to display the
translated messages.

To translate your own strings in the `argparse` output, use `gettext`.

---
Source: Python documentation, https://docs.python.org/3/howto/argparse.html. Licence: PSF License 2, examples 0BSD.
