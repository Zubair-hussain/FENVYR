# Clang Language Extensions: WebAssembly Features

Clang supports the WebAssembly features documented below. For further
information related to the semantics of the builtins, please refer to the [WebAssembly Specification](https://webassembly.github.io/spec/core/).
In this section, when we refer to reference types, we are referring to
WebAssembly reference types, not C++ reference types unless stated
otherwise.

### `__builtin_wasm_table_set`

This builtin function stores a value in a WebAssembly table.
It takes three arguments.
The first argument is the table to store a value into, the second
argument is the index to which to store the value into, and the
third argument is a value of reference type to store in the table.
It returns nothing.

```c++
static __externref_t table[0];
extern __externref_t JSObj;

void store(int index) {
  __builtin_wasm_table_set(table, index, JSObj);
}
```

### `__builtin_wasm_table_get`

This builtin function is the counterpart to `__builtin_wasm_table_set`
and loads a value from a WebAssembly table of reference typed values.
It takes 2 arguments.
The first argument is a table of reference typed values and the
second argument is an index from which to load the value. It returns
the loaded reference typed value.

```c++
static __externref_t table[0];

__externref_t load(int index) {
  __externref_t Obj = __builtin_wasm_table_get(table, index);
  return Obj;
}
```

### `__builtin_wasm_table_size`

This builtin function returns the size of the WebAssembly table.
Takes the table as an argument and returns an unsigned integer (`size_t`)
with the current table size.

```c++
typedef void (*__funcref funcref_t)();
static funcref_t table[0];

size_t getSize() {
  return __builtin_wasm_table_size(table);
}
```

### `__builtin_wasm_table_grow`

This builtin function grows the WebAssembly table by a certain amount.
Currently, as all WebAssembly tables created in C/C++ are zero-sized,
this always needs to be called to grow the table.

It takes three arguments. The first argument is the WebAssembly table
to grow. The second argument is the reference typed value to store in
the new table entries (the initialization value), and the third argument
is the amount to grow the table by. It returns the previous table size
or -1. It will return -1 if not enough space could be allocated.

```c++
typedef void (*__funcref funcref_t)();
static funcref_t table[0];

// grow returns the new table size or -1 on error.
int grow(funcref_t fn, int delta) {
  int prevSize = __builtin_wasm_table_grow(table, fn, delta);
  if (prevSize == -1)
    return -1;
  return prevSize + delta;
}
```

### `__builtin_wasm_table_fill`

This builtin function sets all the entries of a WebAssembly table to a given
reference typed value. It takes four arguments. The first argument is
the WebAssembly table, the second argument is the index that starts the
range, the third argument is the value to set in the new entries, and
the fourth and the last argument is the size of the range. It returns
nothing.

```c++
static __externref_t table[0];

// resets a table by setting all of its entries to a given value.
void reset(__externref_t Obj) {
  int Size = __builtin_wasm_table_size(table);
  __builtin_wasm_table_fill(table, 0, Obj, Size);
}
```

### `__builtin_wasm_table_copy`

This builtin function copies elements from a source WebAssembly table
to a possibly overlapping destination region. It takes five arguments.
The first argument is the destination WebAssembly table, and the second
argument is the source WebAssembly table. The third argument is the
destination index from where the copy starts, the fourth argument is the
source index from where the copy starts, and the fifth and last argument
is the number of elements to copy. It returns nothing.

```c++
static __externref_t tableSrc[0];
static __externref_t tableDst[0];

// Copy nelem elements from [src, src + nelem - 1] in tableSrc to
// [dst, dst + nelem - 1] in tableDst
void copy(int dst, int src, int nelem) {
  __builtin_wasm_table_copy(tableDst, tableSrc, dst, src, nelem);
}
```

### `__builtin_wasm_memory_copy`

This builtin function copies bytes from a source memory to a possibly
overlapping destination region using the WebAssembly `memory.copy` instruction.
It takes five arguments:
1. Destination memory index (must be a constant integer)
2. Source memory index (must be a constant integer)
3. Destination pointer (`void *`)
4. Source pointer (`const void *`)
5. Number of bytes to copy (`size_t`)

It returns nothing. Note that unlike C `memcpy` or `memmove`, `memory.copy`
traps if either pointer is out of bounds even when the number of bytes is zero.

```c++
void copy(void *dst, const void *src, size_t n) {
  __builtin_wasm_memory_copy(0, 0, dst, src, n);
}
```

### `__builtin_wasm_memory_fill`

This builtin function sets bytes in memory using the WebAssembly `memory.fill`
instruction. It takes four arguments:
1. Memory index (must be a constant integer)
2. Destination pointer (`void *`)
3. Byte value to set (passed as `int`, lowest 8 bits used)
4. Number of bytes to set (`size_t`)

It returns nothing. Note that unlike C `memset`, `memory.fill` traps if the
pointer is out of bounds even when the number of bytes is zero.

```c++
void fill(void *dst, int val, size_t n) {
  __builtin_wasm_memory_fill(0, dst, val, n);
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
