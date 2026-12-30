# readability-use-concise-preprocessor-directives

Finds uses of `#if` that can be simplified to `#ifdef` or `#ifndef` and,
since C23 and C++23, uses of `#elif` that can be simplified to `#elifdef`
or `#elifndef`:

```c++
#if defined(MEOW)
#if !defined(MEOW)

// becomes

#ifdef MEOW
#ifndef MEOW
```

Since C23 and C++23:

```c++
#elif defined(MEOW)
#elif !defined(MEOW)

// becomes

#elifdef MEOW
#elifndef MEOW
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/use-concise-preprocessor-directives.html. Licence: Apache-2.0 with LLVM exceptions.
