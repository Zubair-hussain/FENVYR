# bugprone-sizeof-expression: Suspicious usages of 'sizeof(...)' in pointer arithmetic

Arithmetic operators on pointers automatically scale the result with the size
of the pointed typed.
Further use of `sizeof` around pointer arithmetic will typically result in an
unintended result.

### Scaling the result of pointer difference

Subtracting two pointers results in an integer expression (of type
`ptrdiff_t`) which expresses the distance between the two pointed objects in
"number of objects between".
A common mistake is to think that the result is "number of bytes between", and
scale the difference with `sizeof`, such as `P1 - P2 == N * sizeof(T)`
(instead of `P1 - P2 == N`) or `(P1 - P2) / sizeof(T)` instead of
`P1 - P2`.

```c++
void splitFour(const Obj* Objs, size_t N, Obj Delimiter) {
  const Obj *P = Objs;
  while (P < Objs + N) {
    if (*P == Delimiter) {
      break;
    }
  }

  if (P - Objs != 4 * sizeof(Obj)) { // Expecting a distance multiplied by sizeof is suspicious.
    error();
  }
}
```

```c++
void iterateIfEvenLength(int *Begin, int *End) {
  auto N = (Begin - End) / sizeof(int); // Dividing by sizeof() is suspicious.
  if (N % 2)
    return;

  // ...
}
```

### Stepping a pointer with a scaled integer

Conversely, when performing pointer arithmetics to add or subtract from a
pointer, the arithmetic operator implicitly scales the value actually added to
the pointer with the size of the pointee, as `Ptr + N` expects `N` to be
"number of objects to step", and not "number of bytes to step".

Seeing the calculation of a pointer where `sizeof` appears is suspicious,
and the result is typically unintended, often out of bounds.
`Ptr + sizeof(T)` will offset the pointer by `sizeof(T)` elements,
effectively exponentiating the scaling factor to the power of 2.

Similarly, multiplying or dividing a numeric value with the `sizeof` of an
element or the whole buffer is suspicious, because the dimensional connection
between the numeric value and the actual `sizeof` result can not always be
deduced.
While scaling an integer up (multiplying) with `sizeof` is likely **always**
an issue, a scaling down (division) is not always inherently dangerous, in case
the developer is aware that the division happens between an appropriate number
of \_bytes\_ and a `sizeof` value.
Turning `WarnOnOffsetDividedBySizeOf` off will restrict the
warnings to the multiplication case.

This case also checks suspicious `alignof` and `offsetof` usages in
pointer arithmetic, as both return the "size" in bytes and not elements,
potentially resulting in doubly-scaled offsets.

```c++
void printEveryEvenIndexElement(int *Array, size_t N) {
  int *P = Array;
  while (P <= Array + N * sizeof(int)) { // Suspicious pointer arithmetic using sizeof()!
    printf("%d ", *P);

    P += 2 * sizeof(int); // Suspicious pointer arithmetic using sizeof()!
  }
}
```

```c++
struct Message { /* ... */; char Flags[8]; };
void clearFlags(Message *Array, size_t N) {
  const Message *End = Array + N;
  while (Array < End) {
    memset(Array + offsetof(Message, Flags), // Suspicious pointer arithmetic using offsetof()!
           0, sizeof(Message::Flags));
    ++Array;
  }
}
```

For this checked bogus pattern, `cert-arr39-c` redirects here as an alias of
this check.

This check corresponds to the CERT C Coding Standard rule
[ARR39-C. Do not add or subtract a scaled integer to a pointer](https://cmu-sei.github.io/secure-coding-standards/sei-cert-c-coding-standard/rules/arrays-arr/arr39-c/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
