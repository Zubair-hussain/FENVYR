# inspect --- Inspect live objects: Command-line interface

The `inspect` module also provides a basic introspection capability
from the command line.

By default, accepts the name of a module and prints the source of that
module. A class or function within the module can be printed instead by
appending a colon and the qualified name of the target object.

**`--details`**

   Print information about the specified object rather than the source code

Changed in version 3.15

   The `--details` option now supports basic introspection for modules
   without available source code and indicates when modules are frozen.
   It also indicates when the given target reference is not the canonical
   name of the referenced object.

---
Source: Python documentation, https://docs.python.org/3/library/inspect.html. Licence: PSF License 2, examples 0BSD.
