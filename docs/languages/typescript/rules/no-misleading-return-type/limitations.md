# no misleading return type: Limitations

This rule only checks unions that are written in the return type annotation.
It does not look inside type aliases or at their type arguments.
It also skips function types, optional properties, and optional and rest tuple elements.
It skips a property that is not `readonly`, because the callers of the function can assign any value of its type to it.

A type argument of a class or an interface is only compared with returned values of that class or interface, or of one that extends it.
Other returned values, such as an object literal returned for a generic interface, are not compared.
As exceptions, `Array`, `ReadonlyArray`, and `ArrayLike` are also compared with returned arrays and tuples, and `PromiseLike` with returned promises.

The rule does not report when a returned expression is `any` or `unknown`.
It also does not report when TypeScript infers the type of a returned expression from the return type, as it does for `[]` or `new Set()`.

The rule does not report a union when every value returned for it is `null` or `undefined`.
Such a value is often the initial value of a variable or property, and TypeScript keeps that narrowed type after a call that assigns another value ([microsoft/TypeScript#9998](https://github.com/microsoft/TypeScript/issues/9998)).

For the same reason, the rule does not rely on the narrowed type of a variable that another function assigns, or of one that is declared outside the function and reassigned.
When such a variable is returned, the rule uses its declared type.
It does not check a function that reads the narrowed type in any other expression.

The rule cannot tell when a property is assigned, nor when another file assigns a variable, so it reports `'running'` here:

```ts
class Machine {
  status: 'idle' | 'running' = 'idle';

  start(): void {
    this.status = 'running';
  }

  restart(): 'idle' | 'running' {
    this.status = 'idle';
    this.start();
    return this.status;
  }
}
```

To avoid reporting on return types that may describe an external contract, the rule skips overload implementations, contextually typed functions and object methods, inherited or implemented class methods and function-valued fields, decorated members, and members in decorated classes.
It skips a getter when the parameter of its setter has no type annotation, because that parameter takes the return type of the getter.
It skips the members of an abstract class, and of a class that an `extends` or `implements` clause in the same file names, unless they are private, because a member that overrides one of them has to be assignable to it.
It also skips generators.

The rule still reports in a class that only another file extends.
Removing the reported type is then a type error in a subclass that returns it.

The rule follows the types produced by TypeScript's type checker rather than performing separate runtime reachability analysis.
Compiler options therefore affect its results.
When `strictNullChecks` is disabled, `null` and `undefined` constituents are not reported.

The rule treats the end of a function body as reachable after an exhaustive `switch` statement or a call to a function that returns `never`, so it does not report `undefined` or `void` there.

When `noUncheckedIndexedAccess` is disabled, TypeScript gives an indexed access such as `values[0]` a type without `undefined`, although the value can be missing.
The rule treats a returned indexed access as possibly `undefined`, so it does not report `undefined` here:

```ts
function getFirst(values: string[]): string | undefined {
  return values[0];
}
```

This also applies when the indexed access is the operand of `await`, an operand of `??`, `||`, or `&&`, a branch of a conditional expression, or the start of an optional chain.
It does not apply when the value first goes through a variable, a destructuring pattern, or an object or array literal.

---
Source: typescript-eslint, https://typescript-eslint.io/rules/no-misleading-return-type. Licence: MIT.
