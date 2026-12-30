# Clang-Repl: Built in Commands:

clang-repl has some special commands that are of the form `%<something>`. To list all these commands, use the `%help` command:

### Help:

The `%help` command lists all built in clang-repl commands.

```text
clang-repl> %help
```

### Using Dynamic Libraries:

The `%lib` command links a dynamic library.

```text
clang-repl> %lib print.so
clang-repl> #include"print.hpp"
clang-repl> print(9);
9
```

**Generation of dynamic library**

```text
// print.cpp
#include <iostream>
#include "print.hpp"

void print(int a)
{
   std::cout << a << std::endl;
}

// print.hpp
void print (int a);

// Commands
clang++-17  -c -o print.o print.cpp
clang-17 -shared print.o -o print.so
```

### Undo:

The `%undo` command undoes the previous input.

```text
clang-repl> int a = 1; a
(int) 1
clang-repl> %undo
clang-repl> a
In file included from <<< inputs >>>:1:
input_line_2:1:1: error: use of undeclared identifier 'a'
1 | a
* | ^
error: Parsing failed.
```

### Quit:

The `%quit` command terminates clang-repl.

```text
clang-repl> %quit
```

Just like Clang, Clang-Repl can be integrated in existing applications as a library
(using the clangInterpreter library). This turns your C++ compiler into a service that
can incrementally consume and execute code. The **Compiler as A Service** (**CaaS**)
concept helps support advanced use cases such as template instantiations on demand and
automatic language interoperability. It also helps static languages such as C/C++ become
apt for data science.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangRepl.html. Licence: Apache-2.0 with LLVM exceptions.
