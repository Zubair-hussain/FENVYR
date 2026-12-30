# Decorators: Decorator Evaluation

There is a well defined order to how decorators applied to various declarations inside of a class are applied:

1. _Parameter Decorators_, followed by _Method_, _Accessor_, or _Property Decorators_ are applied for each instance member.
2. _Parameter Decorators_, followed by _Method_, _Accessor_, or _Property Decorators_ are applied for each static member.
3. _Parameter Decorators_ are applied for the constructor.
4. _Class Decorators_ are applied for the class.

---
Source: TypeScript documentation by Microsoft, https://www.typescriptlang.org/docs/reference/Decorators.html. Licence: CC BY 4.0, code MIT.
