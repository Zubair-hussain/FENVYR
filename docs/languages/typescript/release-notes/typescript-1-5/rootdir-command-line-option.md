# ES6 Modules: --rootDir command line option

Option [`outDir`](/tsconfig#outDir) duplicates the input hierarchy in the output.
The compiler computes the root of the input files as the longest common path of all input files;
and then uses that to replicate all its substructure in the output.

Sometimes this is not desirable, for instance inputs `FolderA\FolderB\1.ts` and `FolderA\FolderB\2.ts` would result in output structure mirroring `FolderA\FolderB\`.
Now if a new file `FolderA\3.ts` is added to the input, the output structure will pop out to mirror `FolderA\`.

[`rootDir`](/tsconfig#rootDir) specifies the input directory to be mirrored in output instead of computing it.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 1.5.html. Licence: CC BY 4.0, code MIT.
