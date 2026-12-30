# JavaScript resource management

This guide talks about how to do _resource management_ in JavaScript. Resource management is not exactly the same as [memory management](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Memory_management), which is a more advanced topic and usually handled automatically by JavaScript. Resource management is about managing resources that are _not_ automatically cleaned up by JavaScript. Sometimes, it's okay to have some unused objects in memory, because they don't interfere with application logic, but resource leaks often lead to things not working, or a lot of excess memory usage. Therefore, this is not an optional feature about optimization, but a core feature to write correct programs!

> [!NOTE]
> While memory management and resource management are two separate topics, sometimes you can hook into the memory management system to do resource management, as a last resort. For example, if you have a JavaScript object representing a handle of an external resource, you can create a `FinalizationRegistry` to clean up the resource when the handle is garbage collected, because there is definitely no way to access the resource afterwards. However, there is no guarantee that the finalizer will run, so it's not a good idea to rely on it for critical resources.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Resource_management. Licence: CC BY-SA 2.5, code examples CC0.
