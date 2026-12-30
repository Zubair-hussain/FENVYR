# Character classes

Character classes distinguish kinds of characters such as, for example, distinguishing between letters and digits.

```js
const chessStory = "He played the King in a8 and she moved her Queen in c2.";
const regexpCoordinates = /\w\d/g;
console.log(chessStory.match(regexpCoordinates));
// Expected output: Array ["a8", "c2"]

const moods = "happy 🙂, confused 😕, sad 😢";
const regexpEmoticons = /[\u{1F600}-\u{1F64F}]/gu;
console.log(moods.match(regexpEmoticons));
// Expected output: Array ["🙂", "😕", "😢"]
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Regular_expressions/Character_classes. Licence: CC BY-SA 2.5, code examples CC0.
