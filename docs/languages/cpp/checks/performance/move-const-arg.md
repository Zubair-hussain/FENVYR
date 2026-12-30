# performance-move-const-arg

The check warns

- if `std::move()` is called with a constant argument,
- if `std::move()` is called with an argument of a trivially-copyable type,
- if the result of `std::move()` is passed as a const reference argument.

In all three cases, the check will suggest a fix that removes the
`std::move()`.

Here are examples of each of the three cases:

```c++
const string s;
return std::move(s);  // Warning: std::move of the const variable has no effect

int x;
return std::move(x);  // Warning: std::move of the variable of a trivially-copyable type has no effect

void f(const string &s);
string s;
f(std::move(s));  // Warning: passing result of std::move as a const reference argument; no move will actually happen
```

## Options

**`CheckTriviallyCopyableMove`**

If `true`, enables detection of trivially copyable types that do not
have a move constructor. Default is `true`.

**`CheckMoveToConstRef`**

If `true`, enables detection of `std::move()` passed as a const
reference argument. Default is `true`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/performance/move-const-arg.html. Licence: Apache-2.0 with LLVM exceptions.
