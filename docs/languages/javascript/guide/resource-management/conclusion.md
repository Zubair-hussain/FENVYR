# JavaScript resource management: Conclusion

Here are the key components of the resource management system:

- `using` and `await using` declarations for automatic resource disposal.
- The _disposable_ and _async disposable_ protocols, using the `Symbol.dispose` and `Symbol.asyncDispose` respectively, for resources to implement.
- The `DisposableStack` and `AsyncDisposableStack` objects for cases where `using` and `await using` are not suitable.

With proper usage of these APIs, you can create systems interacting with external resources that remain strong and robust against all error conditions without lots of boilerplate code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Resource_management. Licence: CC BY-SA 2.5, code examples CC0.
