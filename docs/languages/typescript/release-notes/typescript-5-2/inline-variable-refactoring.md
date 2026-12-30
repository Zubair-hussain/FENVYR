# `using` Declarations and Explicit Resource Management: Inline Variable Refactoring

TypeScript 5.2 now has a refactoring to inline the contents of a variable to all usage sites.

![A variable called 'path' initialized to a string, having both of its usages replaced](https://devblogs.microsoft.com/typescript/wp-content/uploads/sites/11/2023/06/inline-variable-5-2-beta.gif).

Using the "inline variable" refactoring will eliminate the variable and replace all the variable's usages with its initializer.
Note that this may cause that initializer's side-effects to run at a different time, and as many times as the variable has been used.

For more details, [see the implementing pull request](https://github.com/microsoft/TypeScript/pull/54281).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.2.html. Licence: CC BY 4.0, code MIT.
