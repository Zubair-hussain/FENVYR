# DOMException

The **`DOMException`** interface represents an abnormal event (called an **exception**) that occurs as a result of calling a method or accessing a property of a web API. This is how error conditions are described in web APIs.

Each exception has a **name**, which is a short "PascalCase"-style string identifying the error or abnormal condition.

`DOMException` is a Serializable object, so it can be cloned with `structuredClone()` or copied between [Workers](https://developer.mozilla.org/en-US/docs/Web/API/Worker) using `postMessage()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DOMException. Licence: CC BY-SA 2.5, code examples CC0.
