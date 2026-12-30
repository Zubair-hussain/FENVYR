# google-readability-todo

Finds TODO comments without a username or bug number.

The relevant style guide section is
<https://google.github.io/styleguide/cppguide.html#TODO_Comments>.

Corresponding cpplint.py check: `readability/todo`

## Options

**`Style`**

A string specifying the TODO style for fix-it hints. Accepted values are
`Hyphen` and `Parentheses`. Default is `Hyphen`.

* `Hyphen` will format the fix-it as: `// TODO: username - details`.
* `Parentheses` will format the fix-it as: `// TODO(username): details`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/google/readability-todo.html. Licence: Apache-2.0 with LLVM exceptions.
