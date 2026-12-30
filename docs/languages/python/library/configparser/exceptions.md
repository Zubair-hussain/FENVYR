# configparser --- Configuration file parser: Exceptions

**`Error`**

   Base class for all other `configparser` exceptions.

**`NoSectionError`**

   Exception raised when a specified section is not found.

**`DuplicateSectionError`**

   Exception raised if `ConfigParser.add_section` is called with the name of a section
   that is already present or in strict parsers when a section if found more
   than once in a single input file, string or dictionary.

   Changed in version 3.2
      Added the optional *source* and *lineno* attributes and parameters to
      `__init__`.

**`DuplicateOptionError`**

   Exception raised by strict parsers if a single option appears twice during
   reading from a single file, string or dictionary. This catches misspellings
   and case sensitivity-related errors, e.g. a dictionary may have two keys
   representing the same case-insensitive configuration key.

**`NoOptionError`**

   Exception raised when a specified option is not found in the specified
   section.

**`InterpolationError`**

   Base class for exceptions raised when problems occur performing string
   interpolation.

**`InterpolationDepthError`**

   Exception raised when string interpolation cannot be completed because the
   number of iterations exceeds `MAX_INTERPOLATION_DEPTH`.  Subclass of
   `InterpolationError`.

**`InterpolationMissingOptionError`**

   Exception raised when an option referenced from a value does not exist.
   Subclass of `InterpolationError`.

**`InterpolationSyntaxError`**

   Exception raised when the source text into which substitutions are made does
   not conform to the required syntax.  Subclass of `InterpolationError`.

**`MissingSectionHeaderError`**

   Exception raised when attempting to parse a file which has no section
   headers.

**`ParsingError`**

   Exception raised when errors occur attempting to parse a file.

   Changed in version 3.12
      The `filename` attribute and `__init__` constructor argument were
      removed.  They have been available using the name `source` since 3.2.

**`MultilineContinuationError`**

   Exception raised when a key without a corresponding value is continued with
   an indented line.

   New in version 3.13

**`UnnamedSectionDisabledError`**

   Exception raised when attempting to use the
   `UNNAMED_SECTION` without enabling it.

    New in version 3.14

**`InvalidWriteError`**

   Exception raised when an attempted `ConfigParser.write` would not be parsed
   accurately with a future `ConfigParser.read` call.

   Ex: Writing a key beginning with the `ConfigParser.SECTCRE` pattern
   would parse as a section header when read. Attempting to write this will raise
   this exception.

   New in version 3.14

---
Source: Python documentation, https://docs.python.org/3/library/configparser.html. Licence: PSF License 2, examples 0BSD.
