# Clang-Repl: Basic:

```text
clang-repl> #include <iostream>
clang-repl> int f() { std::cout << "Hello Interpreted World!\n"; return 0; }
clang-repl> auto r = f();
 // Prints Hello Interpreted World!
```

```text
clang-repl> #include<iostream>
clang-repl> using namespace std;
clang-repl> std::cout << "Welcome to CLANG-REPL" << std::endl;
Welcome to CLANG-REPL
// Prints Welcome to CLANG-REPL
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangRepl.html. Licence: Apache-2.0 with LLVM exceptions.
