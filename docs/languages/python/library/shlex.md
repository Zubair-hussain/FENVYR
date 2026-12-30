# shlex --- Simple lexical analysis

**`shlex`**

**Source code:** `Lib/shlex.py`

--------------

The `shlex.shlex` class makes it easy to write lexical analyzers for
simple syntaxes resembling that of the Unix shell.  This will often be useful
for writing minilanguages, (for example, in run control files for Python
applications) or for parsing quoted strings.

The `shlex` module defines the following functions:

**`split(s, comments=False, posix=True)`**

   Split the string *s* using shell-like syntax. If *comments* is `False`
   (the default), the parsing of comments in the given string will be disabled
   (setting the `shlex.commenters` attribute of the
   `shlex.shlex` instance to the empty string).  This function operates
   in POSIX mode by default, but uses non-POSIX mode if the *posix* argument is
   false.

   Changed in version 3.12
      Passing `None` for *s* argument now raises an exception, rather than
      reading `sys.stdin`.

**`join(split_command)`**

   Concatenate the tokens of the list *split_command* and return a string.
   This function is the inverse of `split`.

      >>> from shlex import join
      >>> print(join(['echo', '-n', 'Multiple words']))
      echo -n 'Multiple words'

   The returned value is shell-escaped to protect against injection
   vulnerabilities (see `quote`).

   New in version 3.8

**`quote(s, *, force=False)`**

   Return a shell-escaped version of the string *s*.  The returned value is a
   string that can safely be used as one token in a shell command line, for
   cases where you cannot use a list.

   If *force* is `True`, then *s* is unconditionally quoted,
   even if it is already safe for a shell without being quoted.

   **Warning:**

      The `shlex` module is **only designed for Unix shells**.

      The `quote` function is not guaranteed to be correct on non-POSIX
      compliant shells or shells from other operating systems such as Windows.
      Executing commands quoted by this module on such shells can open up the
      possibility of a command injection vulnerability.

      Consider using functions that pass command arguments with lists such as
      `subprocess.run` with `shell=False`.

   This idiom would be unsafe:

      >>> filename = 'somefile; rm -rf ~'
      >>> command = 'ls -l {}'.format(filename)
      >>> print(command)  # executed by a shell: boom!
      ls -l somefile; rm -rf ~

   `quote` lets you plug the security hole:

      >>> from shlex import quote
      >>> command = 'ls -l {}'.format(quote(filename))
      >>> print(command)
      ls -l 'somefile; rm -rf ~'
      >>> remote_command = 'ssh home {}'.format(quote(command))
      >>> print(remote_command)
      ssh home 'ls -l '"'"'somefile; rm -rf ~'"'"''

   The quoting is compatible with UNIX shells and with `split`:

      >>> from shlex import split
      >>> remote_command = split(remote_command)
      >>> remote_command
      ['ssh', 'home', "ls -l 'somefile; rm -rf ~'"]
      >>> command = split(remote_command[-1])
      >>> command
      ['ls', '-l', 'somefile; rm -rf ~']

   The *force* keyword can be used to produce consistent behavior when
   escaping multiple strings:

      >>> from shlex import quote
      >>> filenames = ['my first file', 'file2', 'file 3']
      >>> filenames_some_escaped = [quote(f) for f in filenames]
      >>> filenames_some_escaped
      ["'my first file'", 'file2', "'file 3'"]
      >>> filenames_all_escaped = [quote(f, force=True) for f in filenames]
      >>> filenames_all_escaped
      ["'my first file'", "'file2'", "'file 3'"]

   New in version 3.3

   Changed in version 3.16
      The *force* keyword was added.

The `shlex` module defines the following class:

**`shlex(instream=None, infile=None, posix=False, punctuation_chars=False)`**

   A `shlex.shlex` instance or subclass instance is a lexical analyzer
   object.  The initialization argument, if present, specifies where to read
   characters from.  It must be a file-/stream-like object with
   `io.TextIOBase.read` and `io.TextIOBase.readline` methods, or
   a string.  If no argument is given, input will be taken from `sys.stdin`.
   The second optional argument is a filename string, which sets the initial
   value of the `shlex.infile` attribute.  If the *instream*
   argument is omitted or equal to `sys.stdin`, this second argument
   defaults to "stdin".  The *posix* argument defines the operational mode:
   when *posix* is not true (default), the `shlex.shlex` instance will
   operate in compatibility mode.  When operating in POSIX mode,
   `shlex.shlex` will try to be as close as possible to the POSIX shell
   parsing rules.  The *punctuation_chars* argument provides a way to make the
   behaviour even closer to how real shells parse.  This can take a number of
   values: the default value, `False`, preserves the behaviour seen under
   Python 3.5 and earlier.  If set to `True`, then parsing of the characters
   `();<>|&` is changed: any run of these characters (considered punctuation
   characters) is returned as a single token.  If set to a non-empty string of
   characters, those characters will be used as the punctuation characters.  Any
   characters in the `wordchars` attribute that appear in
   *punctuation_chars* will be removed from `wordchars`.  See
   `improved-shell-compatibility` for more information. *punctuation_chars*
   can be set only upon `shlex.shlex` instance creation and can't be
   modified later.

   Changed in version 3.6
      The *punctuation_chars* parameter was added.

**See also:**

   Module `configparser`
      Parser for configuration files similar to the Windows `.ini` files.

---
Source: Python documentation, https://docs.python.org/3/library/shlex.html. Licence: PSF License 2, examples 0BSD.
