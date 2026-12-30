# Navigation API: Interfaces

- `NavigateEvent` (experimental)
  - : Event object for the `navigate` event, which fires when [any type of navigation](https://github.com/WICG/navigation-api#appendix-types-of-navigations) is initiated. It provides access to information about that navigation, and most notably the `intercept()`, which allows you to control what happens when the navigation is initiated.
- `Navigation` (experimental)
  - : Allows control over all navigation actions for the current `window` in one central place, including initiating navigations programmatically, examining navigation history entries, and managing navigations as they happen.
- `NavigationActivation` (experimental)
  - : Represents a recent cross-document navigation. It contains the navigation type and current and destination document history entries.
- `NavigationCurrentEntryChangeEvent` (experimental)
  - : Event object for the `currententrychange` event, which fires when the `Navigation.currentEntry` has changed. It provides access to the navigation type, and the previous history entry that was navigated from.
- `NavigationDestination` (experimental)
  - : Represents the destination being navigated to in the current navigation.
- `NavigationHistoryEntry` (experimental)
  - : Represents a single navigation history entry.
- `NavigationPrecommitController` (experimental)
  - : Defines redirect behavior for a navigation precommit handler, when passed into the [`precommitHandler`](https://developer.mozilla.org/en-US/docs/Web/API/NavigateEvent/intercept#precommithandler) callback of a `NavigateEvent.intercept()` method call.
- `NavigationTransition` (experimental)
  - : Represents an ongoing navigation.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigation_API. Licence: CC BY-SA 2.5, code examples CC0.
