# View Transition API: Extensions to other interfaces

- `Document.startViewTransition()`
  - : Starts a new same-document (SPA) view transition and returns a `ViewTransition` object to represent it.
- `PageRevealEvent`
  - : The event object for the `pagereveal` event. During a cross-document navigation, it allows you to manipulate the related view transition (providing access to the relevant `ViewTransition` object) from the document being navigated _to_, if a view transition was triggered by the navigation.
- `PageSwapEvent`
  - : The event object for the `pageswap` event. During a cross-document navigation, it allows you to manipulate the related view transition (providing access to the relevant `ViewTransition` object) from the document being navigated _from_, if a view transition was triggered by the navigation. It also provides access to information on the navigation type and current and destination document history entries.
- The `Window` `pagereveal` event
  - : Fired when a document is first rendered, either when loading a fresh document from the network or activating a document (either from [back/forward cache](https://developer.mozilla.org/en-US/docs/Glossary/bfcache) (bfcache) or [prerender](https://developer.mozilla.org/en-US/docs/Glossary/Prerender)).
- The `Window` `pageswap` event
  - : Fired when a document is about to be unloaded due to a navigation.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/View_Transition_API. Licence: CC BY-SA 2.5, code examples CC0.
