# bugprone-use-after-move: Silencing erroneous warnings

An erroneous warning can be silenced by reinitializing the object after the
move:

```c++
if (i == 1) {
  messages.emplace_back(std::move(str));
  str = "";
}
if (i == 2) {
  std::cout << str;
}
```

If you want to avoid the overhead of actually reinitializing the object,
you can create a dummy function that causes the check to assume the object
was reinitialized:

```c++
template <class T>
void IS_INITIALIZED(T&) {}
```

You can use this as follows:

```c++
if (i == 1) {
  messages.emplace_back(std::move(str));
}
if (i == 2) {
  IS_INITIALIZED(str);
  std::cout << str;
}
```

The check will not output a warning in this case because passing the object
to a function as a non-const pointer or reference counts as a reinitialization
(see section [Reinitialization](#reinitialization) below).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/use-after-move.html. Licence: Apache-2.0 with LLVM exceptions.
