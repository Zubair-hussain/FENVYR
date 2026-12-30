# Clang Language Extensions: Include File Checking Macros

Not all developments systems have the same include files. The
`__has_include` and `__has_include_next` macros allow
you to check for the existence of an include file before doing a possibly
failing `#include` directive. Include file checking macros must be used
as expressions in `#if` or `#elif` preprocessing directives.

### `__has_include`

This function-like macro takes a single file name string argument that is the
name of an include file. It evaluates to 1 if the file can be found using the
include paths, or 0 otherwise:

```c++
// Note the two possible file name string formats.
#if __has_include("myinclude.h") && __has_include(<stdint.h>)
# include "myinclude.h"
#endif
```

To test for this feature, use `#if defined(__has_include)`:

```c++
// To avoid problems with non-clang compilers not having this macro.
#if defined(__has_include)
#if __has_include("myinclude.h")
# include "myinclude.h"
#endif
#endif
```

### `__has_include_next`

This function-like macro takes a single file name string argument that is the
name of an include file. It is like `__has_include` except that it looks for
the second instance of the given file found in the include paths. It evaluates
to 1 if the second instance of the file can be found using the include paths,
or 0 otherwise:

```c++
// Note the two possible file name string formats.
#if __has_include_next("myinclude.h") && __has_include_next(<stdint.h>)
# include_next "myinclude.h"
#endif

// To avoid problems with non-clang compilers not having this macro.
#if defined(__has_include_next)
#if __has_include_next("myinclude.h")
# include_next "myinclude.h"
#endif
#endif
```

Note that `__has_include_next`, like the GNU extension `#include_next`
directive, is intended for use in headers only, and will issue a warning if
used in the top-level compilation file. A warning will also be issued if an
absolute path is used in the file argument.

### `__has_warning`

This function-like macro takes a string literal that represents a command line
option for a warning and returns `true` if that is a valid warning option.

```c++
#if __has_warning("-Wformat")
...
#endif
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
