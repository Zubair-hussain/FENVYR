# `font-variation-settings` CSS property: Description

This property is a low-level mechanism designed to set variable font features where no other way to enable or access those features exist. You should only use it when no basic properties exist to set those features (e.g., `font-weight`, `font-style`).

Font characteristics set using `font-variation-settings` will always override those set using the corresponding basic font properties, e.g., `font-weight`, no matter where they appear in the cascade. In some browsers, this is currently only true when the `@font-face` declaration includes a `font-weight` range.

### Registered and custom axes

Variable font axes come in two types: **registered** and **custom**.

Registered axes are the most commonly encountered — common enough that the authors of the specification felt they were worth standardizing. Note that this doesn't mean that the author has to include all of these in their font.

Here are the registered axes along with their corresponding CSS properties:

<table class="standard-table">
  <thead>
    <tr>
      <th scope="col">Axis Tag</th>
      <th scope="col">CSS Property</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>"wght"</td>
      <td>`font-weight`</td>
    </tr>
    <tr>
      <td>"wdth"</td>
      <td>`font-stretch`</td>
    </tr>
    <tr>
      <td>"slnt" (slant)</td>
      <td>`font-style`: <code>oblique + angle</code></td>
    </tr>
    <tr>
      <td>"ital"</td>
      <td>`font-style`: <code>italic</code></td>
    </tr>
    <tr>
      <td>"opsz"</td>
      <td><p>`font-optical-sizing`</p></td>
    </tr>
  </tbody>
</table>

Custom axes can be anything the font designer wants to vary in their font, for example ascender or descender heights, the size of serifs, or anything else they can imagine. Any axis can be used as long as it is given a unique 4-character axis. Some will end up becoming more common, and may even become registered over time.

> [!NOTE]
> Registered axis tags are identified using lower-case tags, whereas custom axes should be given upper-case tags. Note that font designers aren't forced to follow this practice in any way, and some won't. The important takeaway here is that axis tags are case-sensitive.

To use variable fonts on your operating system, you need to make sure that it is up to date. For example Linux OSes need the latest Linux FreeType version, and macOS before 10.13 does not support variable fonts. If your operating system is not up to date, you will not be able to use variable fonts in web pages or the Firefox Developer Tools.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/font-variation-settings. Licence: CC BY-SA 2.5, code examples CC0.
