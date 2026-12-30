# Implementing content mappers: API integration

Content-mapped SourceFiles can be inspected by the JavaScript API.
For a content-mapped SourceFile, `file.text` is the transformed text, `file.originalText` is the original text, and `file.spanMap` exposes an API for mapping between the two.
Regardless of the `positionEncoding` used by the content mapper, accessing the span map through the JavaScript API always yields UTF-16 positions.

```ts
const mapped = file.spanMap.virtualToOriginalPosition(10);
// { position, fidelity }
// See packages/typescript/src/ast/spanMap.ts for details.
```

If the content mapper provided supplemental outputs for a file, their file names are set on `file.supplementalSourceFileNames`, and those files can be retrieved with `program.getSourceFile(fileName)`.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/content-mappers/Implementation.html. Licence: CC BY 4.0, code MIT.
