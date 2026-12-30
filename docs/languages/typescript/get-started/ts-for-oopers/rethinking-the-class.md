# TypeScript for Java/C# Programmers: Rethinking the Class

C# and Java are what we might call _mandatory OOP_ languages.
In these languages, the _class_ is the basic unit of code organization, and also the basic container of all data _and_ behavior at runtime.
Forcing all functionality and data to be held in classes can be a good domain model for some problems, but not every domain _needs_ to be represented this way.

### Free Functions and Data

In JavaScript, functions can live anywhere, and data can be passed around freely without being inside a pre-defined `class` or `struct`.
This flexibility is extremely powerful.
"Free" functions (those not associated with a class) working over data without an implied OOP hierarchy tend to be the preferred model for writing programs in JavaScript.

### Static Classes

Additionally, certain constructs from C# and Java such as singletons and static classes are unnecessary in TypeScript.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/get-started/TS for OOPers.html. Licence: CC BY 4.0, code MIT.
