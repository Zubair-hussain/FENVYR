# Import Attributes: resolution-mode Supported in All Module Modes

Previously, using `resolution-mode` was only allowed under the `moduleResolution` options `node16` and `nodenext`.
To make it easier to look up modules specifically for type purposes, `resolution-mode` now works appropriately in all other `moduleResolution` options like `bundler`, `node10`, and simply doesn't error under `classic`.

For more information, [see the implementing pull request](https://github.com/microsoft/TypeScript/pull/55725).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.3.html. Licence: CC BY 4.0, code MIT.
