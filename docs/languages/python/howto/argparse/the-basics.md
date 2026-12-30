# Argparse tutorial: The basics

Let us start with a very simple example which does (almost) nothing:

```python
import argparse

parser = argparse.ArgumentParser()
parser.parse_args()
```

Here is the result of running the code:

```shell-session
$ python prog.py
$ python prog.py --help
usage: prog.py [-h]

options:
  -h, --help  show this help message and exit
$ python prog.py --verbose
usage: prog.py [-h]
prog.py: error: unrecognized arguments: --verbose
$ python prog.py foo
usage: prog.py [-h]
prog.py: error: unrecognized arguments: foo
```

Here is what is happening:

* Running the script without any options results in nothing displayed to
  stdout. Not so useful.

* The second one starts to display the usefulness of the `argparse`
  module. We have done almost nothing, but already we get a nice help message.

* The `--help` option, which can also be shortened to `-h`, is the only
  option we get for free (i.e. no need to specify it). Specifying anything
  else results in an error. But even then, we do get a useful usage message,
  also for free.

---
Source: Python documentation, https://docs.python.org/3/howto/argparse.html. Licence: PSF License 2, examples 0BSD.
