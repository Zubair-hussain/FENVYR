# Checks for Never-Initialized Variables: Support for --target es2024 and --lib es2024

TypeScript 5.7 now supports `--target es2024`, which allows users to target ECMAScript 2024 runtimes.
This target primarily enables specifying the new `--lib es2024` which contains many features for `SharedArrayBuffer` and `ArrayBuffer`, `Object.groupBy`, `Map.groupBy`, `Promise.withResolvers`, and more.
It also moves `Atomics.waitAsync` from `--lib es2022` to `--lib es2024`.

Note that as part of the changes to `SharedArrayBuffer` and `ArrayBuffer`, the two now diverge a bit.
To bridge the gap and preserve the underlying buffer type, all `TypedArrays` (like `Uint8Array` and others) [are now also generic](https://github.com/microsoft/TypeScript/pull/59417).

```ts
interface Uint8Array<TArrayBuffer extends ArrayBufferLike = ArrayBufferLike> {
    // ...
}
```

Each `TypedArray` now contains a type parameter named `TArrayBuffer`, though that type parameter has a default type argument so that we can continue to refer to `Int32Array` without explicitly writing out `Int32Array<ArrayBufferLike>`.

If you encounter any issues as part of this update, you may need to update `@types/node`.

[This work](https://github.com/microsoft/TypeScript/pull/58573) was primarily provided thanks to [Kenta Moriuchi](https://github.com/petamoriken)!

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.7.html. Licence: CC BY 4.0, code MIT.
