# Shared Storage API: Concepts and usage

One major source of [privacy](https://developer.mozilla.org/en-US/docs/Web/Privacy) and [security](https://developer.mozilla.org/en-US/docs/Web/Security) problems on the web is the use of cookies set on third-party content embedded in sites (for example via `<iframe>` elements). These cookies can be used to track and profile users, and share information across sites.

To prevent cross-site tracking, browsers are working towards partitioning all storage types, including [Cookies](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/Cookies), [Web Storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API), [IndexedDB](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API), and the [Cache API](https://developer.mozilla.org/en-US/docs/Web/API/Cache). However, a major barrier to achieving this is the need for several legitimate use cases that rely on cross-site information sharing. Examples of such use cases include advertisers wanting to measure the reach of their ads across sites and generate reports, and site owners wanting to customize user experiences based on the group they are in or their previous site interactions.

The Shared Storage API provides a flexible solution for such use cases. It aims to provide the required data storage, processing, and sharing capabilities without the ability to track and profile users.

Like other storage APIs, you can write to shared storage at any time. However, you can only read shared storage data from inside a `worklet`. Worklets provide a secure environment inside which you can process shared storage data and return useful results, but you can't directly share the data with the associated browsing context.

To extract useful results from a shared storage worklet, you need to use an **output gate**. These gates serve specific purposes such as selecting a URL from a provided list to display to the user based on shared storage data. Results meant for the user are shown securely inside a [fenced frame](https://developer.mozilla.org/en-US/docs/Web/API/Fenced_frame_API) where they can't be accessed from the embedding page.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Shared_Storage_API. Licence: CC BY-SA 2.5, code examples CC0.
