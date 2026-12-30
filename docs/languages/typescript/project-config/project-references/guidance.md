# Project References: Guidance

### Overall Structure

With more `tsconfig.json` files, you'll usually want to use [Configuration file inheritance](/docs/handbook/tsconfig-json.html) to centralize your common compiler options.
This way you can change a setting in one file rather than having to edit multiple files.

Another good practice is to have a "solution" `tsconfig.json` file that simply has [`references`](/tsconfig#references) to all of your leaf-node projects and sets [`files`](/tsconfig#files) to an empty array (otherwise the solution file will cause double compilation of files). Note that starting with 3.0, it is no longer an error to have an empty [`files`](/tsconfig#files) array if you have at least one `reference` in a `tsconfig.json` file.

This presents a simple entry point: running `tsc -b` at the root builds all referenced subprojects in dependency order.

### Structuring for relative modules

In general, not much is needed to transition a repo using relative modules.
Simply place a `tsconfig.json` file in each subdirectory of a given parent folder, and add `reference`s to these config files to match the intended layering of the program.
You will need to either set the [`outDir`](/tsconfig#outDir) to an explicit subfolder of the output folder, or set the [`rootDir`](/tsconfig#rootDir) to the common root of all project folders.

### Structuring for outFiles

> Applies to TypeScript 6.0 and below.

Layout for compilations using [`outFile`](/tsconfig#outFile) is more flexible because relative paths don't matter as much.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/project-config/Project References.html. Licence: CC BY 4.0, code MIT.
