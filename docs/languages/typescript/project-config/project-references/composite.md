# Project References: composite

Referenced projects must have the new [`composite`](/tsconfig#composite) setting enabled.
This setting is needed to ensure TypeScript can quickly determine where to find the outputs of the referenced project.
Enabling the [`composite`](/tsconfig#composite) flag changes a few things:

- The [`rootDir`](/tsconfig#rootDir) setting, if not explicitly set, defaults to the directory containing the `tsconfig` file
- All implementation files must be matched by an [`include`](/tsconfig#include) pattern or listed in the [`files`](/tsconfig#files) array. If this constraint is violated, `tsc` will inform you which files weren't specified
- [`declaration`](/tsconfig#declaration) must be turned on

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/project-config/Project References.html. Licence: CC BY 4.0, code MIT.
