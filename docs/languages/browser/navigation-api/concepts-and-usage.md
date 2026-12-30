# Navigation API: Concepts and usage

In SPAs, the page template tends to stay the same during usage, and the content is dynamically rewritten as the user visits different pages or features. As a result, only one distinct page is loaded in the browser, which breaks the expected user experience of navigating back and forth between different locations in the viewing history. This problem can be solved to a degree via the `History API`, but it is not designed for the needs of SPAs. The Navigation API aims to bridge that gap.

The API is accessed via the `Window.navigation` property, which returns a reference to a global `Navigation` object. Each `window` object has its own corresponding `navigation` instance.

### Handling navigations

The `navigation` interface has several associated events, the most notable being the `navigate` event. This is fired when [any type of navigation](https://github.com/WICG/navigation-api#appendix-types-of-navigations) is initiated, meaning that you can control all page navigations from one central place, ideal for routing functionality in SPA frameworks. (This is not the case with the `History API`, where it is sometimes hard to detect and respond to all navigations.) The `navigate` event handler is passed a `NavigateEvent` object, which contains detailed information including details around the navigation's destination, type, whether it contains `POST` form data or a download request, and more.

The `NavigateEvent` object also provides two methods:

- `intercept()` allows you to specify custom behavior for navigations, and can take the following as arguments:
  - Callback handler functions allowing you to specify what happens both _when_ the navigation is committed and _just before_ the navigation is committed. For example, you could load relevant new content into the UI based on the path of the URL navigated to, or redirect the browser to a sign-in page if the URL points to a restricted page and the user is not signed in.
  - Properties that allow you to enable or disable the browser's default focus and scrolling behavior after the navigation occurs.
- `scroll()` allows you to manually initiate the browser's scroll behavior (e.g., to a fragment identifier in the URL), if it makes sense for your code, rather than waiting for the browser to handle it automatically.

Once a navigation is initiated, and your `intercept()` handler is called, a `NavigationTransition` object instance is created (accessible via `Navigation.transition`), which can be used to track the process of the ongoing navigation.

> [!NOTE]
> In this context "transition" refers to the transition between one history entry and another. It isn't related to CSS transitions.

> [!NOTE]
> You can also call `preventDefault()` to stop the navigation entirely for most [navigation types](https://developer.mozilla.org/en-US/docs/Web/API/NavigateEvent/navigationType#value); cancellation of traverse navigations is not yet implemented.

When the promises returned by the `intercept()` handler functions fulfill, the `Navigation` object's `navigatesuccess` event fires, allowing you to run cleanup code after a successful navigation has completed. If they reject, meaning the navigation has failed, `navigateerror` fires instead, allowing you to gracefully handle failure case. There is also a `finished` property on the return value of navigation methods (such as `Navigation.navigate()`), which fulfills or rejects at the same time as the aforementioned events are fired, providing another path for handling the success and failure cases.

> [!NOTE]
> Before the Navigation API was available, to do something similar you'd have to listen for all click events on links, run `e.preventDefault()`, perform the appropriate `History.pushState()` call, then set up the page view based on the new URL. And this wouldn't handle all navigations — only user-initiated link clicks.

### Programmatically updating and traversing the navigation history

As the user navigates through your application, each new location navigated to results in the creation of a navigation history entry. Each history entry is represented by a distinct `NavigationHistoryEntry` object instance. These contain several properties such as the entry's key, URL, and state information. You can get the entry that the user is currently on right now using `Navigation.currentEntry`, and an array of all existing history entries using `Navigation.entries()`. Each `NavigationHistoryEntry` object has a `dispose` event, which fires when the entry is no longer part of the browser history. For example, if the user navigates back three times, then navigates forward to somewhere else, those three history entries will be disposed of.

> [!NOTE]
> The Navigation API only exposes history entries created in the current browsing context that have the same origin as the current page (e.g., not navigations inside embedded `<iframe>`s, or cross-origin navigations), providing an accurate list of all previous history entries just for your app. This makes traversing the history a much less fragile proposition than with the older `History API`.

The `Navigation` object contains all the methods you'll need to update and traverse through the navigation history:

- `navigate()`
  - : Navigates to a new URL, creating a new navigation history entry.
- `reload()`
  - : Reloads the current navigation history entry.
- `back()`
  - : Navigates to the previous navigation history entry, if that is possible.
- `forward()`
  - : Navigates to the next navigation history entry, if that is possible.
- `traverseTo()`
  - : Navigates to a specific navigation history entry identified by its key value, which is obtained via the relevant entry's `NavigationHistoryEntry.key` property.

Each one of the above methods returns an object containing two promises — `{ committed, finished }`. This allows the invoking function to wait on taking further action until:

- `committed` fulfills, meaning that the visible URL has changed and a new `NavigationHistoryEntry` has been created.
- `finished` fulfills, meaning that all promises returned by your `intercept()` handler are fulfilled. This is equivalent to the `NavigationTransition.finished` promise fulfilling, when the `navigatesuccess` event fires, as mentioned earlier.
- either one of the above promises rejects, meaning that the navigation has failed for some reason.

### State

The Navigation API allows you to store state on each history entry. This is developer-defined information — it can be whatever you like. For example, you might want to store a `visitCount` property that records the number of times a view has been visited, or an object containing multiple properties related to UI state, so that state can be restored when a user returns to that view.

To get a `NavigationHistoryEntry`'s state, you call its `getState()` method. It is initially `undefined`, but when state information is set on the entry, it will return the previously-set state information.

Setting state is a bit more nuanced. You can't retrieve the state value and then update it directly — the copy stored on the entry will not change. Instead, you update it while performing a `navigate()` or `reload()` — each one of these optionally takes an options object parameter, which includes a `state` property containing the new state to set on the history entry. When these navigations commit, the state change will be automatically applied.

In some cases however, a state change will be independent from a navigation or reload — for example when a page contains an expandable/collapsible `<details>` element. In this case, you might want to store the expanded/collapsed state in your history entry, so you can restore it when the user returns to the page or restarts their browser. Cases like this are handled using `Navigation.updateCurrentEntry()`. The `currententrychange` will fire when the current entry change is complete.

### Limitations

There are a few perceived limitations with the Navigation API:

1. The current specification doesn't trigger a `navigate` event on a page's first load. This might be fine for sites that use Server Side Rendering (SSR)—your server could return the correct initial state, which is the fastest way to get content to your users. But sites that leverage client-side code to create their pages may need an additional function to initialize the page.
2. The Navigation API operates only within a single frame—the top-level page, or a single specific `<iframe>`. This has some interesting implications that are [further documented in the spec](https://github.com/WICG/navigation-api#warning-backforward-are-not-always-opposites), but in practice, will reduce developer confusion. The previous `History API` has several confusing edge cases, like support for frames, which the Navigation API handles up-front.
3. You can't currently use the Navigation API to programmatically modify or rearrange the history list. It might be useful to have a temporary state, for example navigating the user to a temporary modal that asks them for some information, then going back to the previous URL. In this case, you'd want to delete the temporary modal navigation entry so the user cannot mess up the application flow by hitting the forward button and opening it again.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigation_API. Licence: CC BY-SA 2.5, code examples CC0.
