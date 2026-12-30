# optparse --- Parser for command line options: Choosing an argument parsing library

The standard library includes three argument parsing libraries:

* `getopt`: a module that closely mirrors the procedural C `getopt` API.
* `optparse`: a declarative replacement for `getopt` that
  provides equivalent functionality without requiring each application
  to implement its own procedural option parsing logic.
* `argparse`: a more opinionated alternative to `optparse` that
  provides more functionality by default, at the expense of reduced application
  flexibility in controlling exactly how arguments are processed.

In the absence of more specific argument parsing design constraints, `argparse`
is the recommended choice for implementing command line applications, as it offers
the highest level of baseline functionality with the least application level code.

`getopt` is retained almost entirely for backwards compatibility reasons.
However, it also serves a niche use case as a tool for prototyping and testing
command line argument handling in `getopt`-based C applications.

`optparse` should be considered as an alternative to `argparse` in the
following cases:

* an application is already using `optparse` and doesn't want to risk the
  subtle behavioural changes that may arise when migrating to `argparse`
* the application requires additional control over the way options and
  positional parameters are interleaved on the command line (including
  the ability to disable the interleaving feature completely)
* the application requires additional control over the incremental parsing
  of command line elements (while `argparse` does support this, the
  exact way it works in practice is undesirable for some use cases)
* the application requires additional control over the handling of options
  which accept parameter values that may start with `-` (such as delegated
  options to be passed to invoked subprocesses)
* the application requires some other command line parameter processing
  behavior which `argparse` does not support, but which can be implemented
  in terms of the lower level interface offered by `optparse`

These considerations also mean that `optparse` is likely to provide a
better foundation for library authors writing third party command line
argument processing libraries.

As a concrete example, consider the following two command line argument
parsing configurations, the first using `optparse`, and the second
using `argparse`:

```python
import optparse

if __name__ == '__main__':
    parser = optparse.OptionParser()
    parser.add_option('-o', '--output')
    parser.add_option('-v', dest='verbose', action='store_true')
    opts, args = parser.parse_args()
    process(args, output=opts.output, verbose=opts.verbose)
```

```python
import argparse

if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('-o', '--output')
    parser.add_argument('-v', dest='verbose', action='store_true')
    parser.add_argument('rest', nargs='*')
    args = parser.parse_args()
    process(args.rest, output=args.output, verbose=args.verbose)
```

The most obvious difference is that in the `optparse` version, the non-option
arguments are processed separately by the application after the option processing
is complete. In the `argparse` version, positional arguments are declared and
processed in the same way as the named options.

However, the `argparse` version will also handle some parameter combination
differently from the way the `optparse` version would handle them.
For example (amongst other differences):

* supplying `-o -v` gives `output="-v"` and `verbose=False`
  when using `optparse`, but a usage error with `argparse`
  (complaining that no value has been supplied for `-o/--output`,
  since `-v` is interpreted as meaning the verbosity flag)
* similarly, supplying `-o --` gives `output="--"` and `args=()`
  when using `optparse`, but a usage error with `argparse`
  (also complaining that no value has been supplied for `-o/--output`,
  since `--` is interpreted as terminating the option processing
  and treating all remaining values as positional arguments)
* supplying `-o=foo` gives `output="=foo"` when using `optparse`,
  but gives `output="foo"` with `argparse` (since `=` is special
  cased as an alternative separator for option parameter values)

Whether these differing behaviors in the `argparse` version are
considered desirable or a problem will depend on the specific command line
application use case.

**See also:**

    `click` is a third party argument processing library (originally
    based on `optparse`), which allows command line applications to be
    developed as a set of decorated command implementation functions.

    Other third party libraries, such as `typer` or `msgspec-click`,
    allow command line interfaces to be specified in ways that more effectively
    integrate with static checking of Python type annotations.

---
Source: Python documentation, https://docs.python.org/3/library/optparse.html. Licence: PSF License 2, examples 0BSD.
