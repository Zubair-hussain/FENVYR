# createContext: Troubleshooting

### I can't find a way to change the context value

Code like this specifies the *default* context value:

```js
const ThemeContext = createContext('light');
```

This value never changes. React only uses this value as a fallback if it can't find a matching provider above.

To make context change over time, [add state and wrap components in a context provider.](/reference/react/useContext#updating-data-passed-via-context)

---
Source: React documentation by Meta, https://react.dev/reference/react/createContext. Licence: CC BY 4.0.
