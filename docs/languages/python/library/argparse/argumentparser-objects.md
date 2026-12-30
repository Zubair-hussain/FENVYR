# argparse --- Parser for command-line options, arguments and subcommands: ArgumentParser objects

**`ArgumentParser(prog=None, usage=None, description=None, \`**

                          epilog=None, parents=[], \
                          formatter_class=argparse.HelpFormatter, \
                          prefix_chars='-', fromfile_prefix_chars=None, \
                          argument_default=None, conflict_handler='error', \
                          add_help=True, allow_abbrev=True, exit_on_error=True, \
                          *, suggest_on_error=True, color=True)

   Create a new `ArgumentParser` object. All parameters should be passed
   as keyword arguments. Each parameter has its own more detailed description
   below, but in short they are:

   * prog_ - The name of the program (default: generated from the `__main__`
     module attributes and `sys.argv[0]`)

   * usage_ - The string describing the program usage (default: generated from
     arguments added to parser)

   * description_ - Text to display before the argument help
     (by default, no text)

   * epilog_ - Text to display after the argument help (by default, no text)

   * parents_ - A list of `ArgumentParser` objects whose arguments should
     also be included

   * formatter_class_ - A class for customizing the help output

   * prefix_chars_ - The set of characters that prefix optional arguments
     (default: '-')

   * fromfile_prefix_chars_ - The set of characters that prefix files from
     which additional arguments should be read (default: `None`)

   * argument_default_ - The global default value for arguments
     (default: `None`)

   * conflict_handler_ - The strategy for resolving conflicting optionals
     (usually unnecessary)

   * add_help_ - Add a `-h/--help` option to the parser (default: `True`)

   * allow_abbrev_ - Allows long options to be abbreviated if the
     abbreviation is unambiguous (default: `True`)

   * exit_on_error_ - Determines whether or not `ArgumentParser` exits with
     error info when an error occurs. (default: `True`)

   * suggest_on_error_ - Enables suggestions for mistyped argument choices
     and subparser names (default: `True`)

   * color_ - Allow color output (default: `True`)

   Changed in version 3.5
      *allow_abbrev* parameter was added.

   Changed in version 3.8
      In previous versions, *allow_abbrev* also disabled grouping of short
      flags such as `-vv` to mean `-v -v`.

   Changed in version 3.9
      *exit_on_error* parameter was added.

   Changed in version 3.14
      *suggest_on_error* and *color* parameters were added.

   Changed in version 3.15
      *suggest_on_error* default changed to `True`.

The following sections describe how each of these are used.

### `prog`

By default, `ArgumentParser` calculates the name of the program
to display in help messages depending on the way the Python interpreter was run:

* The `base name` of `sys.argv[0]` if a file was
  passed as argument.
* The Python interpreter name followed by `sys.argv[0]` if a directory or
  a zipfile was passed as argument.
* The Python interpreter name followed by `-m` followed by the
  module or package name if the `-m` option was used.

This default is almost always desirable because it will make the help messages
match the string that was used to invoke the program on the command line.
However, to change this default behavior, another value can be supplied using
the `prog=` argument to `ArgumentParser`:

```python
>>> parser = argparse.ArgumentParser(prog='myprogram')
>>> parser.print_help()
usage: myprogram [-h]

options:
 -h, --help  show this help message and exit
```

Note that the program name, whether determined from `sys.argv[0]`,
from the `__main__` module attributes or from the
`prog=` argument, is available to help messages using the `%(prog)s` format
specifier.

```python
>>> parser = argparse.ArgumentParser(prog='myprogram')
>>> parser.add_argument('--foo', help='foo of the %(prog)s program')
>>> parser.print_help()
usage: myprogram [-h] [--foo FOO]

options:
 -h, --help  show this help message and exit
 --foo FOO   foo of the myprogram program
```

Changed in version 3.14
   The default `prog` value now reflects how `__main__` was actually executed,
   rather than always being `os.path.basename(sys.argv[0])`.

### `usage`

By default, `ArgumentParser` calculates the usage message from the
arguments it contains. The default message can be overridden with the
`usage=` keyword argument:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', usage='%(prog)s [options]')
>>> parser.add_argument('--foo', nargs='?', help='foo help')
>>> parser.add_argument('bar', nargs='+', help='bar help')
>>> parser.print_help()
usage: PROG [options]

positional arguments:
 bar          bar help

options:
 -h, --help   show this help message and exit
 --foo [FOO]  foo help
```

The `%(prog)s` format specifier is available to fill in the program name in
your usage messages.

When a custom usage message is specified for the main parser, you may also want to
consider passing  the `prog` argument to `ArgumentParser.add_subparsers`
or the `prog` and the `usage` arguments to
`_SubParsersAction.add_parser`, to ensure consistent command prefixes and
usage information across subparsers.

### `description`

Most calls to the `ArgumentParser` constructor will use the
`description=` keyword argument.  This argument gives a brief description of
what the program does and how it works.  In help messages, the description is
displayed between the command-line usage string and the help messages for the
various arguments.

By default, the description will be line-wrapped so that it fits within the
given space.  To change this behavior, see the formatter_class_ argument.

### `epilog`

Some programs like to display additional description of the program after the
description of the arguments.  Such text can be specified using the `epilog=`
argument to `ArgumentParser`:

```python
>>> parser = argparse.ArgumentParser(
...     description='A foo that bars',
...     epilog="And that's how you'd foo a bar")
>>> parser.print_help()
usage: argparse.py [-h]

A foo that bars

options:
 -h, --help  show this help message and exit

And that's how you'd foo a bar
```

As with the description_ argument, the `epilog=` text is by default
line-wrapped, but this behavior can be adjusted with the formatter_class_
argument to `ArgumentParser`.

### `parents`

Sometimes, several parsers share a common set of arguments. Rather than
repeating the definitions of these arguments, a single parser with all the
shared arguments and passed to `parents=` argument to `ArgumentParser`
can be used.  The `parents=` argument takes a list of `ArgumentParser`
objects, collects all the positional and optional actions from them, and adds
these actions to the `ArgumentParser` object being constructed:

```python
>>> parent_parser = argparse.ArgumentParser(add_help=False)
>>> parent_parser.add_argument('--parent', type=int)

>>> foo_parser = argparse.ArgumentParser(parents=[parent_parser])
>>> foo_parser.add_argument('foo')
>>> foo_parser.parse_args(['--parent', '2', 'XXX'])
Namespace(foo='XXX', parent=2)

>>> bar_parser = argparse.ArgumentParser(parents=[parent_parser])
>>> bar_parser.add_argument('--bar')
>>> bar_parser.parse_args(['--bar', 'YYY'])
Namespace(bar='YYY', parent=None)
```

Note that most parent parsers will specify `add_help=False`.  Otherwise, the
`ArgumentParser` will see two `-h/--help` options (one in the parent
and one in the child) and raise an error.

**Note:**
   You must fully initialize the parsers before passing them via `parents=`.
   If you change the parent parsers after the child parser, those changes will
   not be reflected in the child.

### `formatter_class`

`ArgumentParser` objects allow the help formatting to be customized by
specifying an alternate formatting class.  Currently, there are four such
classes:

**`RawDescriptionHelpFormatter`**

           RawTextHelpFormatter
           ArgumentDefaultsHelpFormatter
           MetavarTypeHelpFormatter

`RawDescriptionHelpFormatter` and `RawTextHelpFormatter` give
more control over how textual descriptions are displayed.
By default, `ArgumentParser` objects line-wrap the description_ and
epilog_ texts in command-line help messages:

```python
>>> parser = argparse.ArgumentParser(
...     prog='PROG',
...     description='''this description
...         was indented weird
...             but that is okay''',
...     epilog='''
...             likewise for this epilog whose whitespace will
...         be cleaned up and whose words will be wrapped
...         across a couple lines''')
>>> parser.print_help()
usage: PROG [-h]

this description was indented weird but that is okay

options:
 -h, --help  show this help message and exit

likewise for this epilog whose whitespace will be cleaned up and whose words
will be wrapped across a couple lines
```

Passing `RawDescriptionHelpFormatter` as `formatter_class=`
indicates that description_ and epilog_ are already correctly formatted and
should not be line-wrapped:

```python
>>> parser = argparse.ArgumentParser(
...     prog='PROG',
...     formatter_class=argparse.RawDescriptionHelpFormatter,
...     description=textwrap.dedent('''\
...         Please do not mess up this text!
...         --------------------------------
...             I have indented it
...             exactly the way
...             I want it
...         '''))
>>> parser.print_help()
usage: PROG [-h]

Please do not mess up this text!
--------------------------------
   I have indented it
   exactly the way
   I want it

options:
 -h, --help  show this help message and exit
```

`RawTextHelpFormatter` maintains whitespace for all sorts of help text,
including argument descriptions. However, multiple newlines are replaced with
one. If you wish to preserve multiple blank lines, add spaces between the
newlines.

`ArgumentDefaultsHelpFormatter` automatically adds information about
default values to each of the argument help messages:

```python
>>> parser = argparse.ArgumentParser(
...     prog='PROG',
...     formatter_class=argparse.ArgumentDefaultsHelpFormatter)
>>> parser.add_argument('--foo', type=int, default=42, help='FOO!')
>>> parser.add_argument('bar', nargs='*', default=[1, 2, 3], help='BAR!')
>>> parser.print_help()
usage: PROG [-h] [--foo FOO] [bar ...]

positional arguments:
 bar         BAR! (default: [1, 2, 3])

options:
 -h, --help  show this help message and exit
 --foo FOO   FOO! (default: 42)
```

`MetavarTypeHelpFormatter` uses the name of the type_ argument for each
argument as the display name for its values (rather than using the dest_
as the regular formatter does):

```python
>>> parser = argparse.ArgumentParser(
...     prog='PROG',
...     formatter_class=argparse.MetavarTypeHelpFormatter)
>>> parser.add_argument('--foo', type=int)
>>> parser.add_argument('bar', type=float)
>>> parser.print_help()
usage: PROG [-h] [--foo int] float

positional arguments:
  float

options:
  -h, --help  show this help message and exit
  --foo int
```

### `prefix_chars`

Most command-line options will use `-` as the prefix, e.g. `-f/--foo`.
Parsers that need to support different or additional prefix
characters, e.g. for options
like `+f` or `/foo`, may specify them using the `prefix_chars=` argument
to the `ArgumentParser` constructor:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', prefix_chars='-+')
>>> parser.add_argument('+f')
>>> parser.add_argument('++bar')
>>> parser.parse_args('+f X ++bar Y'.split())
Namespace(bar='Y', f='X')
```

The `prefix_chars=` argument defaults to `'-'`. Supplying a set of
characters that does not include `-` will cause `-f/--foo` options to be
disallowed.

### `fromfile_prefix_chars`

Sometimes, when dealing with a particularly long argument list, it
may make sense to keep the list of arguments in a file rather than typing it out
at the command line.  If the `fromfile_prefix_chars=` argument is given to the
`ArgumentParser` constructor, then arguments that start with any of the
specified characters will be treated as files, and will be replaced by the
arguments they contain.  For example:

```python
>>> with open('args.txt', 'w', encoding=sys.getfilesystemencoding()) as fp:
...     fp.write('-f\nbar')
...
>>> parser = argparse.ArgumentParser(fromfile_prefix_chars='@')
>>> parser.add_argument('-f')
>>> parser.parse_args(['-f', 'foo', '@args.txt'])
Namespace(f='bar')
```

Arguments read from a file must be one per line by default (but see also
`ArgumentParser.convert_arg_line_to_args`) and are treated as if they
were in the same place as the original file referencing argument on the command
line.  So in the example above, the expression `['-f', 'foo', '@args.txt']`
is considered equivalent to the expression `['-f', 'foo', '-f', 'bar']`.

**Note:**

   Each line is treated as a single argument, so an empty line is read as an
   empty string (`''`).

`ArgumentParser` uses `filesystem encoding and error handler`
to read the file containing arguments.

The `fromfile_prefix_chars=` argument defaults to `None`, meaning that
arguments will never be treated as file references.

Changed in version 3.12
   `ArgumentParser` changed encoding and errors to read arguments files
   from default (e.g. `locale.getpreferredencoding(False)`
   and `"strict"`) to the `filesystem encoding and error handler`.
   Arguments file should be encoded in UTF-8 instead of ANSI Codepage on Windows.

### `argument_default`

Generally, argument defaults are specified either by passing a default to
`ArgumentParser.add_argument` or by calling the
`ArgumentParser.set_defaults` methods with a specific set of name-value
pairs.  Sometimes however, it may be useful to specify a single parser-wide
default for arguments.  This can be accomplished by passing the
`argument_default=` keyword argument to `ArgumentParser`.  For example,
to globally suppress attribute creation on `ArgumentParser.parse_args`
calls, we supply `argument_default=SUPPRESS`:

```python
>>> parser = argparse.ArgumentParser(argument_default=argparse.SUPPRESS)
>>> parser.add_argument('--foo')
>>> parser.add_argument('bar', nargs='?')
>>> parser.parse_args(['--foo', '1', 'BAR'])
Namespace(bar='BAR', foo='1')
>>> parser.parse_args([])
Namespace()
```

### `allow_abbrev`

Normally, when you pass an argument list to the
`ArgumentParser.parse_args` method of an `ArgumentParser`,
it `recognizes abbreviations` of long options.

This feature can be disabled by setting `allow_abbrev` to `False`:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', allow_abbrev=False)
>>> parser.add_argument('--foobar', action='store_true')
>>> parser.add_argument('--foonley', action='store_false')
>>> parser.parse_args(['--foon'])
usage: PROG [-h] [--foobar] [--foonley]
PROG: error: unrecognized arguments: --foon
```

New in version 3.5

### `conflict_handler`

`ArgumentParser` objects do not allow two actions with the same option
string.  By default, `ArgumentParser` objects raise an exception if an
attempt is made to create an argument with an option string that is already in
use:

```python
>>> parser = argparse.ArgumentParser(prog='PROG')
>>> parser.add_argument('-f', '--foo', help='old foo help')
>>> parser.add_argument('--foo', help='new foo help')
Traceback (most recent call last):
 ..
ArgumentError: argument --foo: conflicting option string(s): --foo
```

Sometimes (e.g. when using parents_) it may be useful to simply override any
older arguments with the same option string.  To get this behavior, the value
`'resolve'` can be supplied to the `conflict_handler=` argument of
`ArgumentParser`:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', conflict_handler='resolve')
>>> parser.add_argument('-f', '--foo', help='old foo help')
>>> parser.add_argument('--foo', help='new foo help')
>>> parser.print_help()
usage: PROG [-h] [-f FOO] [--foo FOO]

options:
 -h, --help  show this help message and exit
 -f FOO      old foo help
 --foo FOO   new foo help
```

Note that `ArgumentParser` objects only remove an action if all of its
option strings are overridden.  So, in the example above, the old `-f/--foo`
action is retained as the `-f` action, because only the `--foo` option
string was overridden.

### `add_help`

By default, `ArgumentParser` objects add an option which simply displays
the parser's help message. If `-h` or `--help` is supplied at the command
line, the `ArgumentParser` help will be printed.

Occasionally, it may be useful to disable the addition of this help option.
This can be achieved by passing `False` as the `add_help=` argument to
`ArgumentParser`:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', add_help=False)
>>> parser.add_argument('--foo', help='foo help')
>>> parser.print_help()
usage: PROG [--foo FOO]

options:
 --foo FOO  foo help
```

The help option is typically `-h/--help`. The exception to this is
if the `prefix_chars=` is specified and does not include `-`, in
which case `-h` and `--help` are not valid options.  In
this case, the first character in `prefix_chars` is used to prefix
the help options:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', prefix_chars='+/')
>>> parser.print_help()
usage: PROG [+h]

options:
  +h, ++help  show this help message and exit
```

### `exit_on_error`

Normally, when you pass an invalid argument list to the `ArgumentParser.parse_args`
method of an `ArgumentParser`, it will print a *message* to `sys.stderr` and exit with a status
code of 2.

If the user would like to catch errors manually, the feature can be enabled by setting
`exit_on_error` to `False`:

```python
>>> parser = argparse.ArgumentParser(exit_on_error=False)
>>> parser.add_argument('--integers', type=int)
_StoreAction(option_strings=['--integers'], dest='integers', nargs=None, const=None, default=None, type=<class 'int'>, choices=None, help=None, metavar=None)
>>> try:
...     parser.parse_args('--integers a'.split())
... except argparse.ArgumentError:
...     print('Catching an argumentError')
...
Catching an argumentError
```

New in version 3.9

### `suggest_on_error`

By default, when a user passes an invalid argument choice or subparser name,
`ArgumentParser` will exit with error info and provide suggestions for
mistyped arguments. The error message will list the permissible argument
choices (if specified) or subparser names, along with a "maybe you meant"
suggestion if a close match is found. Note that this only applies for arguments
when the choices specified are strings:

```python
>>> parser = argparse.ArgumentParser(suggest_on_error=True)
>>> parser.add_argument('--action', choices=['debug', 'dryrun'])
>>> parser.parse_args(['--action', 'debugg'])
usage: tester.py [-h] [--action {debug,dryrun}]
tester.py: error: argument --action: invalid choice: 'debugg', maybe you meant 'debug'? (choose from debug, dryrun)
```

You can disable suggestions by setting `suggest_on_error` to `False`.

New in version 3.14
Changed in version 3.15
   Changed default value of `suggest_on_error` from `False` to `True`.

### `color`

By default, the help message is printed in color using [ANSI escape sequences](https://en.wikipedia.org/wiki/ANSI_escape_code).
If you want plain text help messages, you can disable this `in your local
environment`, or in the argument parser itself
by setting `color` to `False`:

```python
>>> parser = argparse.ArgumentParser(description='Process some integers.',
...                                  color=False)
>>> parser.add_argument('--action', choices=['sum', 'max'])
>>> parser.add_argument('integers', metavar='N', type=int, nargs='+',
...                     help='an integer for the accumulator')
>>> parser.parse_args(['--help'])
```

Note that when `color=True`, colored output depends on both environment
variables and terminal capabilities.  However, if `color=False`, colored
output is always disabled, even if environment variables like `FORCE_COLOR`
are set.

New in version 3.14

To highlight inline code in your description, epilog, or argument `help`
text, you can use single or double backticks:

```python
>>> parser = argparse.ArgumentParser(
...     formatter_class=argparse.RawDescriptionHelpFormatter,
...     description='Run ``python -m myapp`` to start.',
...     epilog='''Examples:
...   `python -m myapp --verbose`
...   ``python -m myapp --config settings.json``
... ''')
>>> parser.add_argument('--foo', help='set the `foo` value')
```

When colors are enabled, the text inside backticks will be displayed in a
distinct color to help examples stand out. When colors are disabled, backticks
are preserved as-is, which is readable in plain text.

New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/library/argparse.html. Licence: PSF License 2, examples 0BSD.
