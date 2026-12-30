# Import Attributes: Consolidation Between tsserverlibrary.js and typescript.js

TypeScript itself ships two library files: `tsserverlibrary.js` and `typescript.js`.
There are certain APIs available only in `tsserverlibrary.js` (like the `ProjectService` API), which may be useful to some importers.
Still, the two are distinct bundles with a lot of overlap, duplicating code in the package.
What's more, it can be challenging to consistently use one over the other due to auto-imports or muscle memory.
Accidentally loading both modules is far too easy, and code may not work properly on a different instance of the API.
Even if it does work, loading a second bundle increases resource usage.

Given this, we've decided to consolidate the two.
`typescript.js` now contains what `tsserverlibrary.js` used to contain, and `tsserverlibrary.js` now simply re-exports `typescript.js`.
Comparing the before/after of this consolidation, we saw the following reduction in package size:

|  | Before | After | Diff | Diff (percent) |
| - | - | - | - | - |
| Packed | 6.90 MiB | 5.48 MiB | -1.42 MiB | -20.61% |
| Unpacked | 38.74 MiB | 30.41 MiB | -8.33 MiB | -21.50% |

|  | Before | After | Diff | Diff (percent) |
| - | - | - | - | - |
| `lib/tsserverlibrary.d.ts` | 570.95 KiB | 865.00 B | -570.10 KiB | -99.85% |
| `lib/tsserverlibrary.js` | 8.57 MiB | 1012.00 B | -8.57 MiB | -99.99% |
| `lib/typescript.d.ts` | 396.27 KiB | 570.95 KiB | +174.68 KiB | +44.08% |
| `lib/typescript.js` | 7.95 MiB | 8.57 MiB | +637.53 KiB | +7.84% |

In other words, this is over a 20.5% reduction in package size.

For more information, you can [see the work involved here](https://github.com/microsoft/TypeScript/pull/55273).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
