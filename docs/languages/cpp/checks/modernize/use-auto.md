# modernize-use-auto

This check is responsible for using the `auto` type specifier for variable
declarations to *improve code readability and maintainability*. For example:

```c++
std::vector<int>::iterator I = my_container.begin();

// transforms to:

auto I = my_container.begin();
```

The `auto` type specifier will only be introduced in situations where the
variable type matches the type of the initializer expression. In other words
`auto` should deduce the same type that was originally spelled in the source.
However, not every situation should be transformed:

```c++
int val = 42;
InfoStruct &I = SomeObject.getInfo();

// Should not become:

auto val = 42;
auto &I = SomeObject.getInfo();
```

In this example using `auto` for builtins doesn't improve readability. In
other situations it makes the code less self-documenting impairing readability
and maintainability. As a result, `auto` is used only introduced in specific
situations described below.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-auto.html. Licence: Apache-2.0 with LLVM exceptions.
