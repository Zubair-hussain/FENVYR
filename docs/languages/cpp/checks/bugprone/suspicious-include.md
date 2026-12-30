# bugprone-suspicious-include

The check detects various cases when an include refers to what appears to be an
implementation file, which often leads to hard-to-track-down ODR violations.

Examples:

```cpp
#include "Dinosaur.hpp"     // OK, .hpp files tend not to have definitions.
#include "Pterodactyl.h"    // OK, .h files tend not to have definitions.
#include "Velociraptor.cpp" // Warning, filename is suspicious.
#include_next <stdio.c>     // Warning, filename is suspicious.
```

## Options

**`IgnoredRegex`**

A regular expression for the file name to be ignored by the check. Default
is empty string.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/suspicious-include.html. Licence: Apache-2.0 with LLVM exceptions.
