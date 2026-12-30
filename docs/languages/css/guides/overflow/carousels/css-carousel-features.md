# Creating CSS carousels: CSS carousel features

The CSS carousel features provide pseudo-elements and pseudo-classes that enable the creation of carousels using only CSS and HTML, with the browser handling most of the scrolling and link references in a flexible and consistent manner. These features are as follows:

- `::scroll-button()`
  - : Generated inside a scroll container, these pseudo-elements represent scroll buttons, which scroll the container in a specified direction.
- `::scroll-marker-group`
  - : Generated inside a scroll container; used to collect together and lay out scroll markers.
- `::scroll-marker`
  - : Generated inside the children of a scroll container ancestor or within a scroll container's columns, to represent their scroll markers. These can be selected to scroll the container to their associated child elements or column, and are collected inside the scroll container's `::scroll-marker-group` for layout purposes.
- `:target-current`
  - : Used to select the currently active scroll marker and style it. The ability to style the active scroll marker is important for both usability and accessibility.
- `:target-before` and `:target-after`
  - : Used to select and style scroll markers before and after the currently active scroll marker, respectively. They are useful for styling navigation items that come before and after the active navigation position, indicating items the user has already viewed and those that are still to come.
- `::column`
  - : Represents the individual columns generated when a container is set to display its content in multiple columns via [CSS multi-column layout](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Multicol_layout). The `::column` pseudo-element can be used in conjunction with `::scroll-marker` to generate a scroll marker for each column.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Overflow/Carousels. Licence: CC BY-SA 2.5, code examples CC0.
