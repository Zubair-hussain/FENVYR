# bugprone-use-after-move: Reinitialization

The check considers a variable to be reinitialized in the following cases:

- The variable occurs on the left-hand side of an assignment.
- The variable is passed to a function as a non-const pointer or non-const
  lvalue reference. (It is assumed that the variable may be an out-parameter
  for the function.)
- `clear()` or `assign()` is called on the variable and the variable is
  of one of the standard container types `basic_string`, `vector`,
  `deque`, `forward_list`, `list`, `set`, `map`, `multiset`,
  `multimap`, `unordered_set`, `unordered_map`, `unordered_multiset`,
  `unordered_multimap`.
- `reset()` is called on the variable and the variable is of type
  `std::unique_ptr`, `std::shared_ptr`, `std::weak_ptr`,
  `std::optional`, or `std::any`.
- A member function marked with the `[[clang::reinitializes]]` attribute is
  called on the variable.
- The variable is passed as an argument to `std::tie` on the left-hand
  side of an assignment (e.g. `std::tie(a, b) = f(...)`). The tuple
  assignment operator writes back through the stored references, which
  reinitializes each named variable.

If the variable in question is a struct and an individual member variable of
that struct is written to, the check does not consider this to be a
reinitialization -- even if, eventually, all member variables of the struct are
written to. For example:

```c++
struct S {
  std::string str;
  int i;
};
S s = { "Hello, world!\n", 42 };
S s_other = std::move(s);
s.str = "Lorem ipsum";
s.i = 99;
```

The check will not consider `s` to be reinitialized after the last line;
instead, the line that assigns to `s.str` will be flagged as a use-after-move.
This is intentional as this pattern of reinitializing a struct is error-prone.
For example, if an additional member variable is added to `S`, it is easy to
forget to add the reinitialization for this additional member. Instead, it is
safer to assign to the entire struct in one go, and this will also avoid the
use-after-move warning.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/use-after-move.html. Licence: Apache-2.0 with LLVM exceptions.
