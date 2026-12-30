# Basic Server Component: Server + Client Components

<SandpackRSC>

```js
import Counter from './Counter';

export default function App() {
  return (
    <div>
      <h1>Server Component</h1>
      <p>This text is rendered on the server.</p>
      <Counter />
    </div>
  );
}
```

```js
'use client';
import { useState } from 'react';

export default function Counter() {
  const [count, setCount] = useState(0);
  return (
    <button onClick={() => setCount(count + 1)}>
      Count: {count}
    </button>
  );
}
```

</SandpackRSC>

---
Source: React documentation by Meta, https://react.dev/learn/rsc-sandbox-test. Licence: CC BY 4.0.
