# modernize-use-auto: New expressions

Frequently, when a pointer is declared and initialized with `new`, the
pointee type is written twice: in the declaration type and in the
`new` expression. In this case, the declaration type can be replaced with
`auto` improving readability and maintainability.

```c++
TypeName *my_pointer = new TypeName(my_param);

// becomes

auto *my_pointer = new TypeName(my_param);
```

The check will also replace the declaration type in multiple declarations, if
the following conditions are satisfied:

- All declared variables have the same type (i.e. all of them are pointers to
  the same type).
- All declared variables are initialized with a `new` expression.
- The types of all the new expressions are the same than the pointee of the
  declaration type.

```c++
TypeName *my_first_pointer = new TypeName, *my_second_pointer = new TypeName;

// becomes

auto *my_first_pointer = new TypeName, *my_second_pointer = new TypeName;
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-auto.html. Licence: Apache-2.0 with LLVM exceptions.
