# `page-orientation` CSS at-rule descriptor

The **`page-orientation`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) descriptor for the `@page` at-rule controls the rotation of a printed page. It handles the flow of content across pages when the orientation of a page is changed. This behavior differs from the [`size`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@page/size) descriptor in that a user can define the direction in which to rotate the page.

This descriptor helps with the layout and orientation of printed documents, especially when documents are printed double-sided. A user can specify how the pages will be rotated when printed. This is particularly useful to lay out content such as tables, which may be wider than the rest of the content, in a different orientation.

> [!NOTE]
> [Margin boxes](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@page#margin_at-rules) and other positional elements have no special interaction with this descriptor. Margins are laid out as normal in the unrotated page, then rotated along with everything else.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/At-rules/@page/page-orientation. Licence: CC BY-SA 2.5, code examples CC0.
