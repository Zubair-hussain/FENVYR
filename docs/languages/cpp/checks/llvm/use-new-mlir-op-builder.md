# llvm-mlir-op-builder

Checks for uses of MLIR's old/to be deprecated `OpBuilder::create<T>` form
and suggests using `T::create` instead.

## Example

```cpp
builder.create<FooOp>(builder.getUnknownLoc(), "baz");
```

Transforms to:

```cpp
FooOp::create(builder, builder.getUnknownLoc(), "baz");
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/llvm/use-new-mlir-op-builder.html. Licence: Apache-2.0 with LLVM exceptions.
