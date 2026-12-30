# argparse --- Parser for command-line options, arguments and subcommands: Other utilities

### Subcommands

**`ArgumentParser.add_subparsers(*, [title], [description], [prog], \`**

                                          [parser_class], [action], \
                                          [dest], [required], \
                                          [help], [metavar])

   Many programs split up their functionality into a number of subcommands,
   for example, the `svn` program can invoke subcommands like ``svn
   checkout`, `svn update`, and `svn commit``.  Splitting up functionality
   this way can be a particularly good idea when a program performs several
   different functions which require different kinds of command-line arguments.
   `ArgumentParser` supports the creation of such subcommands with the
   `add_subparsers` method.  The `add_subparsers` method is normally
   called with no arguments and returns a special action object.  This object
   has a single method, `_SubParsersAction.add_parser`, which takes a
   command name and any `ArgumentParser` constructor arguments, and
   returns an `ArgumentParser` object that can be modified as usual.

   Description of parameters:

   * *title* - title for the sub-parser group in help output; by default
     "subcommands" if description is provided, otherwise uses title for
     positional arguments

   * *description* - description for the sub-parser group in help output, by
     default `None`

   * *prog* - usage information that will be displayed with subcommand help,
     by default the name of the program and any positional arguments before the
     subparser argument

   * *parser_class* - class which will be used to create sub-parser instances, by
     default the class of the current parser (e.g. `ArgumentParser`)

   * action_ - the basic type of action to be taken when this argument is
     encountered at the command line

   * dest_ - name of the attribute under which subcommand name will be
     stored; by default `None` and no value is stored

   * required_ - Whether or not a subcommand must be provided, by default
     `False` (added in 3.7)

   * help_ - help for sub-parser group in help output, by default `None`

   * metavar_ - placeholder shown in usage and the subparsers' help entry
     instead of `{cmd1, cmd2, ...}`; by default `None`.
     Individual subcommand names are unchanged.

   Some example usage:

```python
>>> # create the top-level parser
>>> parser = argparse.ArgumentParser(prog='PROG')
>>> parser.add_argument('--foo', action='store_true', help='foo help')
>>> subparsers = parser.add_subparsers(help='subcommand help')
>>>
>>> # create the parser for the "a" command
>>> parser_a = subparsers.add_parser('a', help='a help')
>>> parser_a.add_argument('bar', type=int, help='bar help')
>>>
>>> # create the parser for the "b" command
>>> parser_b = subparsers.add_parser('b', help='b help')
>>> parser_b.add_argument('--baz', choices=('X', 'Y', 'Z'), help='baz help')
>>>
>>> # parse some argument lists
>>> parser.parse_args(['a', '12'])
Namespace(bar=12, foo=False)
>>> parser.parse_args(['--foo', 'b', '--baz', 'Z'])
Namespace(baz='Z', foo=True)
```

   Note that the object returned by `ArgumentParser.parse_args` will only contain
   attributes for the main parser and the subparser that was selected by the
   command line (and not any other subparsers).  So in the example above, when
   the `a` command is specified, only the `foo` and `bar` attributes are
   present, and when the `b` command is specified, only the `foo` and
   `baz` attributes are present.

   If a subparser defines an argument with the same `dest` as the parent
   parser, the two share a single namespace attribute, so the parent's value
   won't be retained. Users should give them  distinct `dest` values to
   keep both.

   Similarly, when a help message is requested from a subparser, only the help
   for that particular parser will be printed.  The help message will not
   include parent parser or sibling parser messages.  (A help message for each
   subparser command, however, can be given by supplying the `help=` argument
   to `_SubParsersAction.add_parser` as above.)

```python
>>> parser.parse_args(['--help'])
usage: PROG [-h] [--foo] {a,b} ...

positional arguments:
  {a,b}   subcommand help
    a     a help
    b     b help

options:
  -h, --help  show this help message and exit
  --foo   foo help

>>> parser.parse_args(['a', '--help'])
usage: PROG a [-h] bar

positional arguments:
  bar     bar help

options:
  -h, --help  show this help message and exit

>>> parser.parse_args(['b', '--help'])
usage: PROG b [-h] [--baz {X,Y,Z}]

options:
  -h, --help     show this help message and exit
  --baz {X,Y,Z}  baz help
```

   The `ArgumentParser.add_subparsers` method also supports `title` and `description`
   keyword arguments.  When either is present, the subparser's commands will
   appear in their own group in the help output.  For example:

```python
>>> parser = argparse.ArgumentParser()
>>> subparsers = parser.add_subparsers(title='subcommands',
...                                    description='valid subcommands',
...                                    help='additional help')
>>> subparsers.add_parser('foo')
>>> subparsers.add_parser('bar')
>>> parser.parse_args(['-h'])
usage:  [-h] {foo,bar} ...

options:
  -h, --help  show this help message and exit

subcommands:
  valid subcommands

  {foo,bar}   additional help
```

   One particularly effective way of handling subcommands is to combine the use
   of the `ArgumentParser.add_subparsers` method with calls to `ArgumentParser.set_defaults` so
   that each subparser knows which Python function it should execute.  For
   example:

```python
>>> # subcommand functions
>>> def foo(args):
...     print(args.x * args.y)
...
>>> def bar(args):
...     print('((%s))' % args.z)
...
>>> # create the top-level parser
>>> parser = argparse.ArgumentParser()
>>> subparsers = parser.add_subparsers(required=True)
>>>
>>> # create the parser for the "foo" command
>>> parser_foo = subparsers.add_parser('foo')
>>> parser_foo.add_argument('-x', type=int, default=1)
>>> parser_foo.add_argument('y', type=float)
>>> parser_foo.set_defaults(func=foo)
>>>
>>> # create the parser for the "bar" command
>>> parser_bar = subparsers.add_parser('bar')
>>> parser_bar.add_argument('z')
>>> parser_bar.set_defaults(func=bar)
>>>
>>> # parse the args and call whatever function was selected
>>> args = parser.parse_args('foo 1 -x 2'.split())
>>> args.func(args)
2.0
>>>
>>> # parse the args and call whatever function was selected
>>> args = parser.parse_args('bar XYZYX'.split())
>>> args.func(args)
((XYZYX))
```

   This way, you can let `ArgumentParser.parse_args` do the job of calling the
   appropriate function after argument parsing is complete.  Associating
   functions with actions like this is typically the easiest way to handle the
   different actions for each of your subparsers.  However, if it is necessary
   to check the name of the subparser that was invoked, the `dest` keyword
   argument to the `ArgumentParser.add_subparsers` call will work:

```python
>>> parser = argparse.ArgumentParser()
>>> subparsers = parser.add_subparsers(dest='subparser_name')
>>> subparser1 = subparsers.add_parser('1')
>>> subparser1.add_argument('-x')
>>> subparser2 = subparsers.add_parser('2')
>>> subparser2.add_argument('y')
>>> parser.parse_args(['2', 'frobble'])
Namespace(subparser_name='2', y='frobble')
```

   Changed in version 3.7
      New *required* keyword-only parameter.

   Changed in version 3.14
      Subparser's *prog* is no longer affected by a custom usage message in
      the main parser.

**`_SubParsersAction.add_parser(name, *, help=None, aliases=None, \`**

                                         deprecated=False, **kwargs)

   Create and return a new `ArgumentParser` object for the
   subcommand *name*.

   The *name* argument is the name of the sub-command.

   The *help* argument provides a short description for this sub-command.

   The *aliases* argument allows providing alternative names for this
   sub-command. For example:

```python
>>> parser = argparse.ArgumentParser()
>>> subparsers = parser.add_subparsers()
>>> checkout = subparsers.add_parser('checkout', aliases=['co'])
>>> checkout.add_argument('foo')
>>> parser.parse_args(['co', 'bar'])
Namespace(foo='bar')
```

   The *deprecated* argument, if `True`, marks the sub-command as
   deprecated and will issue a warning when used. For example:

```python
>>> parser = argparse.ArgumentParser(prog='chicken.py')
>>> subparsers = parser.add_subparsers()
>>> fly = subparsers.add_parser('fly', deprecated=True)
>>> args = parser.parse_args(['fly'])
chicken.py: warning: command 'fly' is deprecated
Namespace()
```

   All other keyword arguments are passed directly to the
   `ArgumentParser` constructor.

   New in version 3.13
      Added the *deprecated* parameter.

### FileType objects

**`FileType(mode='r', bufsize=-1, encoding=None, errors=None)`**

   The `FileType` factory creates objects that can be passed to the type
   argument of `ArgumentParser.add_argument`.  Arguments that have
   `FileType` objects as their type will open command-line arguments as
   files with the requested modes, buffer sizes, encodings and error handling
   (see the `open` function for more details):

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('--raw', type=argparse.FileType('wb', 0))
>>> parser.add_argument('out', type=argparse.FileType('w', encoding='UTF-8'))
>>> parser.parse_args(['--raw', 'raw.dat', 'file.txt'])
Namespace(out=<_io.TextIOWrapper name='file.txt' mode='w' encoding='UTF-8'>, raw=<_io.FileIO name='raw.dat' mode='wb'>)
```

   FileType objects understand the pseudo-argument `'-'` and automatically
   convert this into `sys.stdin` for readable `FileType` objects and
   `sys.stdout` for writable `FileType` objects:

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('infile', type=argparse.FileType('r'))
>>> parser.parse_args(['-'])
Namespace(infile=<_io.TextIOWrapper name='<stdin>' encoding='UTF-8'>)
```

   **Note:**

      If one argument uses *FileType* and then a subsequent argument fails,
      an error is reported but the file is not automatically closed.
      This can also clobber the output files.
      In this case, it would be better to wait until after the parser has
      run and then use the `with`-statement to manage the files.

   Changed in version 3.4
      Added the *encoding* and *errors* parameters.

   Deprecated since version 3.14

### Argument groups

**`ArgumentParser.add_argument_group(title=None, description=None, *, \`**

                                              [argument_default], [conflict_handler])

   By default, `ArgumentParser` groups command-line arguments into
   "positional arguments" and "options" when displaying help
   messages. When there is a better conceptual grouping of arguments than this
   default one, appropriate groups can be created using the
   `add_argument_group` method:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', add_help=False)
>>> group = parser.add_argument_group('group')
>>> group.add_argument('--foo', help='foo help')
>>> group.add_argument('bar', help='bar help')
>>> parser.print_help()
usage: PROG [--foo FOO] bar

group:
  bar    bar help
  --foo FOO  foo help
```

   The `add_argument_group` method returns an argument group object which
   has an `ArgumentParser.add_argument` method just like a regular
   `ArgumentParser`.  When an argument is added to the group, the parser
   treats it just like a normal argument, but displays the argument in a
   separate group for help messages.  The `add_argument_group` method
   accepts *title* and *description* arguments which can be used to
   customize this display:

```python
>>> parser = argparse.ArgumentParser(prog='PROG', add_help=False)
>>> group1 = parser.add_argument_group('group1', 'group1 description')
>>> group1.add_argument('foo', help='foo help')
>>> group2 = parser.add_argument_group('group2', 'group2 description')
>>> group2.add_argument('--bar', help='bar help')
>>> parser.print_help()
usage: PROG [--bar BAR] foo

group1:
  group1 description

  foo    foo help

group2:
  group2 description

  --bar BAR  bar help
```

   The optional, keyword-only parameters argument_default_ and conflict_handler_
   allow for finer-grained control of the behavior of the argument group. These
   parameters have the same meaning as in the `ArgumentParser` constructor,
   but apply specifically to the argument group rather than the entire parser.

   Note that any arguments not in your user-defined groups will end up back
   in the usual "positional arguments" and "optional arguments" sections.

   Within each argument group, arguments are displayed in help output in the
   order in which they are added.

      Calling `add_argument_group` on an argument group now raises an
      exception. This nesting was never supported, often failed to work
      correctly, and was unintentionally exposed through inheritance.

   Deprecated since version 3.14
      Passing prefix_chars_ to `add_argument_group`
      is now deprecated.

**`ArgumentGroup`**

   The type of objects returned by `ArgumentParser.add_argument_group`.
   Its `ArgumentParser.add_argument` and
   `ArgumentParser.add_mutually_exclusive_group` methods work as on
   `ArgumentParser`.  Use `ArgumentParser.add_argument_group`
   to create instances.  Only the methods documented here are part of the
   public API; other attributes and methods are implementation details.

   New in version 3.16
      The private `_ArgumentGroup` name remains as an alias.

### Mutual exclusion

**`ArgumentParser.add_mutually_exclusive_group(required=False)`**

   Create a mutually exclusive group. `argparse` will make sure that only
   one of the arguments in the mutually exclusive group was present on the
   command line:

```python
>>> parser = argparse.ArgumentParser(prog='PROG')
>>> group = parser.add_mutually_exclusive_group()
>>> group.add_argument('--foo', action='store_true')
>>> group.add_argument('--bar', action='store_false')
>>> parser.parse_args(['--foo'])
Namespace(bar=True, foo=True)
>>> parser.parse_args(['--bar'])
Namespace(bar=False, foo=False)
>>> parser.parse_args(['--foo', '--bar'])
usage: PROG [-h] [--foo | --bar]
PROG: error: argument --bar: not allowed with argument --foo
```

   The `add_mutually_exclusive_group` method also accepts a *required*
   argument, to indicate that at least one of the mutually exclusive arguments
   is required:

```python
>>> parser = argparse.ArgumentParser(prog='PROG')
>>> group = parser.add_mutually_exclusive_group(required=True)
>>> group.add_argument('--foo', action='store_true')
>>> group.add_argument('--bar', action='store_false')
>>> parser.parse_args([])
usage: PROG [-h] (--foo | --bar)
PROG: error: one of the following arguments is required: --foo, --bar
```

   Note that currently mutually exclusive argument groups do not support the
   *title* and *description* arguments of
   `ArgumentParser.add_argument_group`. However, a mutually exclusive
   group can be added to an argument group that has a title and description.
   For example:

```python
>>> parser = argparse.ArgumentParser(prog='PROG')
>>> group = parser.add_argument_group('Group title', 'Group description')
>>> exclusive_group = group.add_mutually_exclusive_group(required=True)
>>> exclusive_group.add_argument('--foo', help='foo help')
>>> exclusive_group.add_argument('--bar', help='bar help')
>>> parser.print_help()
usage: PROG [-h] (--foo FOO | --bar BAR)

options:
  -h, --help  show this help message and exit

Group title:
  Group description

  --foo FOO   foo help
  --bar BAR   bar help
```

      Calling `add_argument_group` or `add_mutually_exclusive_group`
      on a mutually exclusive group now raises an exception. This nesting was
      never supported, often failed to work correctly, and was unintentionally
      exposed through inheritance.

**`MutuallyExclusiveGroup`**

   The type of objects returned by
   `ArgumentParser.add_mutually_exclusive_group`.
   Its `ArgumentParser.add_argument` method works as on
   `ArgumentParser`.  Use
   `ArgumentParser.add_mutually_exclusive_group` to create instances.
   Only the `add_argument` method documented here is part of the public API;
   other attributes and methods are implementation details.

   New in version 3.16
      The private `_MutuallyExclusiveGroup` name remains as an alias.

### Parser defaults

**`ArgumentParser.set_defaults(**kwargs)`**

   Most of the time, the attributes of the object returned by `parse_args`
   will be fully determined by inspecting the command-line arguments and the argument
   actions.  `set_defaults` allows some additional
   attributes that are determined without any inspection of the command line to
   be added:

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('foo', type=int)
>>> parser.set_defaults(bar=42, baz='badger')
>>> parser.parse_args(['736'])
Namespace(bar=42, baz='badger', foo=736)
```

   Note that defaults can be set at both the parser level using `set_defaults`
   and at the argument level using `add_argument`. If both are called for the
   same argument, the last default set for an argument is used:

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('--foo', default='bar')
>>> parser.set_defaults(foo='spam')
>>> parser.parse_args([])
Namespace(foo='spam')
```

   Parser-level defaults can be particularly useful when working with multiple
   parsers.  See the `ArgumentParser.add_subparsers` method for an
   example of this type.

**`ArgumentParser.get_default(dest)`**

   Get the default value for a namespace attribute, as set by either
   `ArgumentParser.add_argument` or by
   `ArgumentParser.set_defaults`:

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('--foo', default='badger')
>>> parser.get_default('foo')
'badger'
```

### Printing help

In most typical applications, `ArgumentParser.parse_args` will take
care of formatting and printing any usage or error messages.  However, several
formatting methods are available:

**`ArgumentParser.print_usage(file=None)`**

   Print a brief description of how the `ArgumentParser` should be
   invoked on the command line.  If *file* is `None`, `sys.stdout` is
   assumed.

**`ArgumentParser.print_help(file=None)`**

   Print a help message, including the program usage and information about the
   arguments registered with the `ArgumentParser`.  If *file* is
   `None`, `sys.stdout` is assumed.

There are also variants of these methods that simply return a string instead of
printing it:

**`ArgumentParser.format_usage()`**

   Return a string containing a brief description of how the
   `ArgumentParser` should be invoked on the command line.

**`ArgumentParser.format_help()`**

   Return a string containing a help message, including the program usage and
   information about the arguments registered with the `ArgumentParser`.

### Partial parsing

**`ArgumentParser.parse_known_args(args=None, namespace=None)`**

   Sometimes a script only needs to handle a specific set of command-line
   arguments, leaving any unrecognized arguments for another script or program.
   In these cases, the `ArgumentParser.parse_known_args` method can be
   useful.

   This method works similarly to `ArgumentParser.parse_args`, but it does
   not raise an error for extra, unrecognized arguments. Instead, it parses the
   known arguments and returns a two item tuple that contains the populated
   namespace and the list of any unrecognized arguments.

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('--foo', action='store_true')
>>> parser.add_argument('bar')
>>> parser.parse_known_args(['--foo', '--badger', 'BAR', 'spam'])
(Namespace(bar='BAR', foo=True), ['--badger', 'spam'])
```

**Warning:**
   `Prefix matching` rules apply to
   `ArgumentParser.parse_known_args`. The parser may consume an option even if it's just
   a prefix of one of its known options, instead of leaving it in the remaining
   arguments list.

### Customizing file parsing

**`ArgumentParser.convert_arg_line_to_args(arg_line)`**

   Arguments that are read from a file (see the *fromfile_prefix_chars*
   keyword argument to the `ArgumentParser` constructor) are read one
   argument per line. `convert_arg_line_to_args` can be overridden for
   fancier reading.

   This method takes a single argument *arg_line* which is a string read from
   the argument file.  It returns a list of arguments parsed from this string.
   The method is called once per line read from the argument file, in order.

   A useful override of this method is one that treats each space-separated word
   as an argument.  The following example demonstrates how to do this:

```python
class MyArgumentParser(argparse.ArgumentParser):
    def convert_arg_line_to_args(self, arg_line):
        return arg_line.split()
```

   Note that with this override an argument can no longer contain spaces, since
   each space-separated word becomes a separate argument.

### Exiting methods

**`ArgumentParser.exit(status=0, message=None)`**

   This method terminates the program, exiting with the specified *status*
   and, if given, it prints a *message* to `sys.stderr` before that.
   The user can override this method to handle these steps differently:

```python
class ErrorCatchingArgumentParser(argparse.ArgumentParser):
    def exit(self, status=0, message=None):
        if status:
            raise Exception(f'Exiting because of an error: {message}')
        exit(status)
```

**`ArgumentParser.error(message)`**

   This method prints a usage message, including the *message*, to
   `sys.stderr` and terminates the program with a status code of 2.

### Intermixed parsing

**`ArgumentParser.parse_intermixed_args(args=None, namespace=None)`**

**`ArgumentParser.parse_known_intermixed_args(args=None, namespace=None)`**

   A number of Unix commands allow the user to intermix optional arguments with
   positional arguments.  The `ArgumentParser.parse_intermixed_args`
   and `ArgumentParser.parse_known_intermixed_args` methods
   support this parsing style.

   These parsers do not support all the `argparse` features, and will raise
   exceptions if unsupported features are used.  In particular, subparsers,
   positional arguments with
   `nargs=argparse.REMAINDER`, and mutually exclusive
   groups that include both optionals and positionals are not supported.

   The following example shows the difference between
   `ArgumentParser.parse_known_args` and
   `ArgumentParser.parse_intermixed_args`: the former returns ``['2',
   '3']`` as unparsed arguments, while the latter collects all the positionals
   into `rest`.

```python
>>> parser = argparse.ArgumentParser()
>>> parser.add_argument('--foo')
>>> parser.add_argument('cmd')
>>> parser.add_argument('rest', nargs='*', type=int)
>>> parser.parse_known_args('doit 1 --foo bar 2 3'.split())
(Namespace(cmd='doit', foo='bar', rest=[1]), ['2', '3'])
>>> parser.parse_intermixed_args('doit 1 --foo bar 2 3'.split())
Namespace(cmd='doit', foo='bar', rest=[1, 2, 3])
```

   `ArgumentParser.parse_known_intermixed_args` returns a two item tuple
   containing the populated namespace and the list of remaining argument strings.
   `ArgumentParser.parse_intermixed_args` raises an error if there are any
   remaining unparsed argument strings.

   New in version 3.7

### Registering custom types or actions

**`ArgumentParser.register(registry_name, value, object)`**

   Sometimes it's desirable to use a custom string in error messages to provide
   more user-friendly output. In these cases, `register` can be used to
   register custom actions or types with a parser and allow you to reference the
   type by their registered name instead of their callable name.

   The `register` method accepts three arguments - a *registry_name*,
   specifying the internal registry where the object will be stored (e.g.,
   `action`, `type`), *value*, which is the key under which the object will
   be registered, and object, the callable to be registered.

   The following example shows how to register a custom type with a parser:

```python
>>> import argparse
>>> parser = argparse.ArgumentParser()
>>> parser.register('type', 'hexadecimal integer', lambda s: int(s, 16))
>>> parser.add_argument('--foo', type='hexadecimal integer')
_StoreAction(option_strings=['--foo'], dest='foo', nargs=None, const=None, default=None, type='hexadecimal integer', choices=None, required=False, help=None, metavar=None, deprecated=False)
>>> parser.parse_args(['--foo', '0xFA'])
Namespace(foo=250)
>>> parser.parse_args(['--foo', '1.2'])
usage: PROG [-h] [--foo FOO]
PROG: error: argument --foo: invalid 'hexadecimal integer' value: '1.2'
```

---
Source: Python documentation, https://docs.python.org/3/library/argparse.html. Licence: PSF License 2, examples 0BSD.
