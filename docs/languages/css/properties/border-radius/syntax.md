# `border-radius` CSS property: Syntax

```css
/* The syntax of the first radius allows one to four values */
/* Radius is set for all 4 sides */
border-radius: 10px;

/* top-left-and-bottom-right | top-right-and-bottom-left */
border-radius: 10px 5%;

/* top-left | top-right-and-bottom-left | bottom-right */
border-radius: 2px 4px 2px;

/* top-left | top-right | bottom-right | bottom-left */
border-radius: 1px 0 3px 4px;

/* The syntax of the second radius allows one to four values */
/* (first radius values) / radius */
border-radius: 10px / 20px;

/* (first radius values) / top-left-and-bottom-right | top-right-and-bottom-left */
border-radius: 10px 5% / 20px 30px;

/* (first radius values) / top-left | top-right-and-bottom-left | bottom-right */
border-radius: 10px 5px 2em / 20px 25px 30%;

/* (first radius values) / top-left | top-right | bottom-right | bottom-left */
border-radius: 10px 5% / 20px 25em 30px 35em;

/* Global values */
border-radius: inherit;
border-radius: initial;
border-radius: revert;
border-radius: revert-layer;
border-radius: unset;
```

The `border-radius` property is specified as:

- one, two, three, or four `&lt;length&gt;` or `&lt;percentage&gt;` values. This is used to set a single radius for the corners.
- followed optionally by "/" and one, two, three, or four `<length>` or `<percentage>` values. This is used to set an additional radius, so you can have elliptical corners.

### Values

<table>
  <tbody>
    <tr>
      <td><em>radius</em></td>
      <td><img alt="A light blue rectangle with a light gray border. All 4 corners are rounded." src="all-corner.png" /></td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in each corner of the border. It is used only in the
        one-value syntax.
      </td>
    </tr>
    <tr>
      <td><em>top-left-and-bottom-right</em></td>
      <td>
        <img alt="A light blue rectangle with a light gray border. The 2 corners on the top left and the bottom right have are rounded." src="top-left-bottom-right.png" />
      </td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in the top-left and bottom-right corners of the element's
        box. It is used only in the two-value syntax.
      </td>
    </tr>
    <tr>
      <td><em>top-right-and-bottom-left</em></td>
      <td>
        <img alt="A light blue rectangle with a light gray border. The 2 corners on the top right and the bottom left are rounded." src="top-right-bottom-left.png" />
      </td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in the top-right and bottom-left corners of the element's
        box. It is used only in the two- and three-value syntaxes.
      </td>
    </tr>
    <tr>
      <td><em>top-left</em></td>
      <td><img alt="A light blue rectangle with a light gray border. The corner on the top left is rounded." src="top-left.png" /></td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in the top-left corner of the element's box. It is used
        only in the three- and four-value syntaxes.
      </td>
    </tr>
    <tr>
      <td><em>top-right</em></td>
      <td><img alt="A light blue rectangle with a light gray border. The corner on the top right is rounded." src="top-right.png" /></td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in the top-right corner of the element's box. It is used
        only in the four-value syntax.
      </td>
    </tr>
    <tr>
      <td><em>bottom-right</em></td>
      <td><img alt="A light blue rectangle with a light gray border. The bottom right corner is rounded." src="bottom-right.png" /></td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in the bottom-right corner of the element's box. It is
        used only in the three- and four-value syntaxes.
      </td>
    </tr>
    <tr>
      <td><em>bottom-left</em></td>
      <td><img alt="A light blue rectangle with a light gray border. The bottom left corner is rounded." src="bottom-left.png" /></td>
      <td>
        Is a `&lt;length&gt;` or a
        `&lt;percentage&gt;` denoting a radius to use
        for the border in the bottom-left corner of the element's box. It is
        used only in the four-value syntax.
      </td>
    </tr>
  </tbody>
</table>

- `&lt;length&gt;`
  - : Denotes the size of the circle radius, or the semi-major and semi-minor axes of the ellipse, using length values. Negative values are invalid.
- `&lt;percentage&gt;`
  - : Denotes the size of the circle radius, or the semi-major and semi-minor axes of the ellipse, using percentage values. Percentages for the horizontal axis refer to the width of the box; percentages for the vertical axis refer to the height of the box. Negative values are invalid.

For example:

```css
border-radius: 1em / 5em;

/* It is equivalent to: */
border-top-left-radius: 1em 5em;
border-top-right-radius: 1em 5em;
border-bottom-right-radius: 1em 5em;
border-bottom-left-radius: 1em 5em;
```

```css
border-radius: 4px 3px 6px / 2px 4px;

/* It is equivalent to: */
border-top-left-radius: 4px 2px;
border-top-right-radius: 3px 4px;
border-bottom-right-radius: 6px 2px;
border-bottom-left-radius: 3px 4px;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/border-radius. Licence: CC BY-SA 2.5, code examples CC0.
