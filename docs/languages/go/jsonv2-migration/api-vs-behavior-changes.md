# encoding/json/v2 Migration Guide: API vs behavior changes

For simple marshaling and unmarshaling, the Go APIs are largely compatible at the language level, and thus the API migration is trivial.
For example, `b, err := json.Marshal(v)` will continue to compile simply by switching `import "encoding/json"` to `import "encoding/json/v2"`.

The difficult part of migrating from v1 to v2 is not the API differences, but behavior changes in marshaling and unmarshaling.
Consider this program:

```
package main

import (
	"encoding/json"
	"fmt"
)

type Pet struct {
	Name      string
	Nicknames []string
}

func main() {
	pets := []Pet{
		{Name: "Oliver", Nicknames: []string{"Ollie", "Olliepop"}},
		{Name: "Remi"},
	}
	b, err := json.Marshal(pets)
	if err != nil {
		panic(err)
	}
	fmt.Println(string(b))
}
```

When [run](/play/p/Us887UVmEwm), this outputs:

```
[{"Name":"Oliver","Nicknames":["Ollie","Olliepop"]},{"Name":"Remi","Nicknames":null}]
```

If we trivially migrate this program to `encoding/json/v2` by changing the import, the program still compiles.
When [run](/play/p/E-SprmrVHZF), it outputs:

```
[{"Name":"Oliver","Nicknames":["Ollie","Olliepop"]},{"Name":"Remi","Nicknames":[]}]
```

Notice that the "Nicknames" field for Remi has changed from `null` to `[]`.
If this were a new program, using an empty array is likely a nice improvement, but in an existing application downstream consumers of this output may be depending on the presence of `null`, so this change may break them.

---
Source: The Go project, https://go.dev/doc/jsonv2-migration. Licence: BSD 3-Clause, text CC BY 4.0.
