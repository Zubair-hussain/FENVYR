# configparser --- Configuration file parser

**`configparser`**

**Source code:** `Lib/configparser.py`

--------------

This module provides the `ConfigParser` class which implements a basic
configuration language which provides a structure similar to what's found in
Microsoft Windows INI files.  You can use this to write Python programs which
can be customized by end users easily.

**Note:**

   This library does *not* interpret or write the value-type prefixes used in
   the Windows Registry extended version of INI syntax.

**Warning:**
   Be cautious when parsing data from untrusted sources. A malicious
   INI file may cause the decoder to consume considerable CPU and memory
   resources. Limiting the size of data to be parsed is recommended.

**See also:**

   Module `tomllib`
      TOML is a well-specified format for application configuration files.
      It is specifically designed to be an improved version of INI.

   Module `shlex`
      Support for creating Unix shell-like mini-languages which can also
      be used for application configuration files.

   Module `json`
      The `json` module implements a subset of JavaScript syntax which is
      sometimes used for configuration, but does not support comments.

   import configparser

   import os
   os.remove("example.ini")
   os.remove("override.ini")

---
Source: Python documentation, https://docs.python.org/3/library/configparser.html. Licence: PSF License 2, examples 0BSD.
