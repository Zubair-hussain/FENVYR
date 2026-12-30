# `using` Declarations and Explicit Resource Management: Comma Completions for Object Members

It can be easy to forget to add a comma when adding a new property to an object.
Previously, if you forgot a comma and requested auto-completion, TypeScript would confusingly give poor unrelated completion results.

TypeScript 5.2 now gracefully provides object member completions when you're missing a comma.
But to just skip past hitting you with a syntax error, it will *also* auto-insert the missing comma.

![Properties in an object literal are completed despite missing a comma after a prior property. When the property name is completed, the missing comma is automatically inserted.](https://devblogs.microsoft.com/typescript/wp-content/uploads/sites/11/2023/06/comma-completions-5-2-beta.gif)

For more information, [see the implementation here](https://github.com/microsoft/TypeScript/pull/52899).

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/release-notes/TypeScript 5.2.html. Licence: CC BY 4.0, code MIT.
