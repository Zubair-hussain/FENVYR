# HTMLSelectElement: Example

### Get information about the selected option

```js
/* assuming we have the following HTML
<select id='s'>
    <option>First</option>
    <option selected>Second</option>
    <option>Third</option>
</select>
*/

const select = document.getElementById("s");

// return the index of the selected option
console.log(select.selectedIndex); // 1

// return the value of the selected option
console.log(select.options[select.selectedIndex].value); // Second
```

A better way to track changes to the user's selection is to watch for the `change` event to occur on the `<select>`. This will tell you when the value changes, and you can then update anything you need to. See [the example provided](https://developer.mozilla.org/en-US/docs/Web/API/HTMLElement/change_event#select_element) in the documentation for the `change` event for details.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLSelectElement. Licence: CC BY-SA 2.5, code examples CC0.
