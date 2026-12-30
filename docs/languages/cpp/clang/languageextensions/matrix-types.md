# Clang Language Extensions: Matrix Types

Clang provides an extension for matrix types, which is currently being
implemented. See `the draft specification` for more details.

For example, the code below uses the matrix types extension to multiply two 4x4
float matrices and add the result to a third 4x4 matrix.

```c++
typedef float m4x4_t __attribute__((matrix_type(4, 4)));

m4x4_t f(m4x4_t a, m4x4_t b, m4x4_t c) {
  return a + b * c;
}
```

The matrix type extension also supports operations on a matrix and a scalar.

```c++
typedef float m4x4_t __attribute__((matrix_type(4, 4)));

m4x4_t f(m4x4_t a) {
  return (a + 23) * 12;
}
```

The matrix type extension supports division on a matrix and a scalar but not on a matrix and a matrix.

```c++
typedef float m4x4_t __attribute__((matrix_type(4, 4)));

m4x4_t f(m4x4_t a) {
  a = a / 3.0;
  return a;
}
```

The matrix type extension supports compound assignments for addition, subtraction, and multiplication on matrices
and on a matrix and a scalar, provided their types are consistent.

```c++
typedef float m4x4_t __attribute__((matrix_type(4, 4)));

m4x4_t f(m4x4_t a, m4x4_t b) {
  a += b;
  a -= b;
  a *= b;
  a += 23;
  a -= 12;
  return a;
}
```

The matrix type extension supports explicit casts. Implicit type conversion between matrix types is not allowed.

```c++
typedef int ix5x5 __attribute__((matrix_type(5, 5)));
typedef float fx5x5 __attribute__((matrix_type(5, 5)));

fx5x5 f1(ix5x5 i, fx5x5 f) {
  return (fx5x5) i;
}

template <typename X>
using matrix_4_4 = X __attribute__((matrix_type(4, 4)));

void f2() {
  matrix_5_5<double> d;
  matrix_5_5<int> i;
  i = (matrix_5_5<int>)d;
  i = static_cast<matrix_5_5<int>>(d);
}
```

The matrix type extension supports column and row major memory layouts, but not
all builtins are supported with row-major layout. The layout defaults to column
major and can be specified using `-fmatrix-memory-layout`. To enable column
major layout, use `-fmatrix-memory-layout=column-major`, and for row major
layout use `-fmatrix-memory-layout=row-major`

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
