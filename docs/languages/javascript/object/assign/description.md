# Object.assign(): Description

Properties in the target object are overwritten by properties in the sources if they
have the same `key`. Later sources' properties
overwrite earlier ones.

The `Object.assign()` method only copies _enumerable_ and
_own_ properties from a source object to a target object. It uses
`[[Get]]` on the source and `[[Set]]` on the target, so it will
invoke [getters](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/get) and [setters](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Functions/set). Therefore it
_assigns_ properties, versus copying or defining new properties. This may make it
unsuitable for merging new properties into a prototype if the merge sources contain
getters.

For copying property definitions (including their enumerability) into prototypes, use
`Object.getOwnPropertyDescriptor()` and
`Object.defineProperty()` instead.

Both `String` and `Symbol` properties are copied.

In case of an error, for example if a property is non-writable, a
`TypeError` is raised, and the `target` object is
changed if any properties are added before the error is raised.

> [!NOTE]
> `Object.assign()` does not throw on [`null`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/null) or `undefined` sources.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Object/assign. Licence: CC BY-SA 2.5, code examples CC0.
