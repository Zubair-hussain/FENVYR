# Source Annotations: General Purpose Annotations

### Null Pointer Checking

#### Attribute 'nonnull'

The analyzer recognizes the GCC attribute 'nonnull', which indicates that a
function expects that a given function parameter is not a null pointer.
Specific details of the syntax of using the 'nonnull' attribute can be found in
[GCC's documentation](https://gcc.gnu.org/onlinedocs/gcc/Common-Function-Attributes.html#index-nonnull-function-attribute).

Both the Clang compiler and GCC will flag warnings for simple cases where a
null pointer is directly being passed to a function with a 'nonnull' parameter
(e.g., as a constant). The analyzer extends this checking by using its deeper
symbolic analysis to track what pointer values are potentially null and then
flag warnings when they are passed in a function call via a 'nonnull'
parameter.

**Example**

```c
int bar(int*p, int q, int *r) __attribute__((nonnull(1,3)));

int foo(int *p, int *q) {
   return !p ? bar(q, 2, p)
             : bar(p, 2, q);
}
```

Running `scan-build` over this source produces the following output:

### Custom Assertion Handlers

The analyzer exploits code assertions by pruning off paths where the
assertion condition is false. The idea is capture any program invariants
specified in the assertion that the developer may know but is not immediately
apparent in the code itself. In this way assertions make implicit assumptions
explicit in the code, which not only makes the analyzer more accurate when
finding bugs, but can help others better able to understand your code as well.
It can also help remove certain kinds of analyzer false positives by pruning off
false paths.

In order to exploit assertions, however, the analyzer must understand when it
encounters an "assertion handler". Typically assertions are
implemented with a macro, with the macro performing a check for the assertion
condition and, when the check fails, calling an assertion handler. For
example, consider the following code fragment:

```c
void foo(int *p) {
  assert(p != NULL);
}
```

When this code is preprocessed on Mac OS X it expands to the following:

```c
void foo(int *p) {
  (__builtin_expect(!(p != NULL), 0) ? __assert_rtn(__func__, "t.c", 4, "p != NULL") : (void)0);
}
```

In this example, the assertion handler is `__assert_rtn`. When called,
most assertion handlers typically print an error and terminate the program. The
analyzer can exploit such semantics by ending the analysis of a path once it
hits a call to an assertion handler.

The trick, however, is that the analyzer needs to know that a called function
is an assertion handler; otherwise the analyzer might assume the function call
returns and it will continue analyzing the path where the assertion condition
failed. This can lead to false positives, as the assertion condition usually
implies a safety condition (e.g., a pointer is not null) prior to performing
some action that depends on that condition (e.g., dereferencing a pointer).

The analyzer knows about several well-known assertion handlers, but can
automatically infer if a function should be treated as an assertion handler if
it is annotated with the 'noreturn' attribute or the (Clang-specific)
'analyzer_noreturn' attribute. Note that, currently, clang does not support
these attributes on Objective-C methods and C++ methods.

#### Attribute 'noreturn'

The 'noreturn' attribute is a GCC attribute that can be placed on the
declarations of functions. It means exactly what its name implies: a function
with a 'noreturn' attribute should never return.

Specific details of the syntax of using the 'noreturn' attribute can be found
in [GCC's documentation](https://gcc.gnu.org/onlinedocs/gcc/Common-Function-Attributes.html#index-noreturn-function-attribute).

Not only does the analyzer exploit this information when pruning false paths,
but the compiler also takes it seriously and will generate different code (and
possibly better optimized) under the assumption that the function does not
return.

**Example**

On Mac OS X, the function prototype for `__assert_rtn` (declared in
`assert.h`) is specifically annotated with the 'noreturn' attribute:

```c
void __assert_rtn(const char *, const char *, int, const char *) __attribute__((__noreturn__));
```

#### Attribute 'analyzer_noreturn' (Clang-specific)

The Clang-specific 'analyzer_noreturn' attribute is almost identical to
'noreturn' except that it is ignored by the compiler for the purposes of code
generation.

This attribute is useful for annotating assertion handlers that actually
*can* return, but for the purpose of using the analyzer we want to
pretend that such functions do not return.

Because this attribute is Clang-specific, its use should be conditioned with
the use of preprocessor macros.

**Example**

```c
#ifndef CLANG_ANALYZER_NORETURN
#if __has_feature(attribute_analyzer_noreturn)
#define CLANG_ANALYZER_NORETURN __attribute__((analyzer_noreturn))
#else
#define CLANG_ANALYZER_NORETURN
#endif
#endif

void my_assert_rtn(const char *, const char *, int, const char *) CLANG_ANALYZER_NORETURN;
```

### Dynamic Memory Modeling Annotations

If a project uses custom functions for dynamic memory management (that e.g. act as wrappers around `malloc`/`free` or `new`/`delete` in C++) and the analyzer cannot "see" the `_definitions_` of these functions, it's possible to annotate their declarations to let the analyzer model their behavior. (Otherwise the analyzer cannot know that the opaque `my_free()` is basically equivalent to a standard `free()` call.)

**Note:** **This page only provides a brief list of these annotations.** For a full documentation, see the main [Attributes in Clang](../../AttributeReference.md#ownership-holds-ownership-returns-ownership-takes-clang-static-analyzer) page.

#### Attribute 'ownership_returns' (Clang-specific)

Use this attribute to mark functions that return dynamically allocated memory.
The first argument is the type of the allocation (e.g. `malloc`, `new`, or any other identifier).
An optional second argument is the 1-based index of the function parameter that specifies the allocation size in bytes.
The referenced parameter must have an integral type.

This attribute may appear at most once per function declaration.

```c
// Without size argument:
void __attribute((ownership_returns(malloc))) *my_malloc(size_t sz);

// With size argument (describes that the 1st parameter represents the allocation size in bytes):
void __attribute((ownership_returns(malloc, 1))) *my_sized_malloc(size_t sz);
```

#### Attribute 'ownership_takes' (Clang-specific)

Use this attribute to mark functions that deallocate memory. Takes two arguments: the type of the allocation (e.g. `malloc` or `new`) and the index of the parameter that is being deallocated (counting from 1).

```c
void __attribute((ownership_takes(malloc, 1))) my_free(void *);
```

#### Attribute 'ownership_holds' (Clang-specific)

Use this attribute to mark functions that take ownership of memory and will deallocate it at some unspecified point in the future. Takes two arguments: the type of the allocation (e.g. `malloc` or `new`) and the index of the parameter that is being held (counting from 1).

```c
void __attribute((ownership_holds(malloc, 2))) store_in_table(int key, record_t *val);
```

The annotations `ownership_takes` and `ownership_holds` both prevent memory leak reports (concerning the specified parameter); the difference between them is that using taken memory is a use-after-free error, while using held memory is assumed to be legitimate. However, releasing the held memory or passing it to another holding call is reported by the analyzer as an "attempt to release non-owned memory".

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/Annotations.html. Licence: Apache-2.0 with LLVM exceptions.
