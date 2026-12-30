# Document: cookie property

The `Document` property `cookie` lets you read and write [cookies](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Cookies) associated with the document.
It serves as a getter and setter for the actual values of the cookies.

> [!NOTE]
> The `document.cookie` can be a source of performance issues because it is a synchronous API and blocks the main thread when reading cookies across processes or performing I/O operations. Developers should if possible use the asynchronous [Cookie Store API](https://developer.mozilla.org/en-US/docs/Web/API/Cookie_Store_API) to manage cookies.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/cookie. Licence: CC BY-SA 2.5, code examples CC0.
