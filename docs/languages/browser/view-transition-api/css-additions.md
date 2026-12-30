# View Transition API: CSS additions

### At-rules

- `@view-transition`
  - : In the case of a cross-document navigation, `@view-transition` is used to opt in the current and destination documents to undergo a view transition.

### Properties

- `view-transition-name`
  - : Specifies the view transition snapshot that selected elements will participate in, which enables an element to be animated separately from the rest of the page during a view transition.
- `view-transition-class`
  - : Provides an additional method of styling selected elements that have a `view-transition-name`.
- `view-transition-scope`
  - : Enables the discoverability of elements with `view-transition-name` values set on them (and therefore the creation of view transition [snapshots](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using#an_aside_on_snapshots)) to be isolated to a specific element subtree.

### Pseudo-classes

- `:active-view-transition`
  - : Matches elements when a view transition is in progress.
- `:active-view-transition-type()`
  - : Matches elements when a view transition with one or more specific types is in progress.

### Pseudo-elements

- `::view-transition`
  - : The root of the view transitions overlay, which contains all view transitions and sits over the top of all other page content.
- `::view-transition-group()`
  - : The root of a single view transition.
- `::view-transition-image-pair()`
  - : The container for a view transition's old and new views — before and after the transition.
- `::view-transition-old()`
  - : A static snapshot of the old view, before the transition.
- `::view-transition-new()`
  - : A live representation of the new view, after the transition.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/View_Transition_API. Licence: CC BY-SA 2.5, code examples CC0.
