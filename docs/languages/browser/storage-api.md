# Storage API

The [Storage Standard](https://storage.spec.whatwg.org/) defines a shared storage system designed to be used by all APIs and technologies that websites can use to store data in a user's browser.

The data stored for a website which is managed by the Storage Standard usually includes [IndexedDB databases](https://developer.mozilla.org/en-US/docs/Web/API/IndexedDB_API) and [Cache API data](https://developer.mozilla.org/en-US/docs/Web/API/Cache), but may include other kind of site-accessible data such as [Web Storage API data](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API).

The Storage API gives websites the ability to find out how much space they can use, how much they are already using, and even control whether or not they need to be alerted before the user agent disposes of data in order to make room for other things.

This article gives an overview of the way user agents store and maintain websites' data. For more information about storage limits and eviction, see [Browser storage quotas and eviction criteria](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria).

This article also gives an overview of the `StorageManager` interface used to estimate available storage for a site.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Storage_API. Licence: CC BY-SA 2.5, code examples CC0.
