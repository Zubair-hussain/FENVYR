# `view-transition-scope` CSS property: Description

During [the view transition process](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using#the_view_transition_process), the browser captures snapshots of elements that have a non-`none` `view-transition-name` set on them. These snapshots are then animated via CSS animations.

One issue that can arise during this process is naming collisions between elements involved in a view transition. You can't have the same `view-transition-name` set on multiple elements — if you do, the browser throws an `InvalidStateError` when the `Element.startViewTransition()` method is called to start the transition.

You could solve this problem by setting a `view-transition-name` of [`match-element`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/view-transition-name#match-element) on the elements to let the browser auto-assign internal unique names. However, this won't work if you are including multiple components from different sources that you don't control. A naming collision might still occur.

The `view-transition-scope` property allows view transitions to be self-contained. When `view-transition-scope: all` is set on an element, it limits the transition scope to that element and its descendants, which can be used to solve the above problem.

Whenever an [element-scoped view transition](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API/Using_element-scoped) is triggered, the browser automatically sets `view-transition-scope: all` on the transition root element, ensuring that only elements inside the transition scope are snapshotted and animated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/view-transition-scope. Licence: CC BY-SA 2.5, code examples CC0.
