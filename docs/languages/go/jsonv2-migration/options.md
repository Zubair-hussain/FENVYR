# encoding/json/v2 Migration Guide: Options

All of the places where v2 behavior diverges from v1 are covered by [`Options`](/pkg/encoding/json/v2#Options) which allow specifying the v1 behavior using the v2 API.
To use the v2 API, but specify all v1 behaviors, use [`DefaultOptionsV1`](/pkg/encoding/json#DefaultOptionsV1):

```
package main

import (
	jsonv1 "encoding/json"
	"encoding/json/v2"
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
	b, err := json.Marshal(pets, jsonv1.DefaultOptionsV1())
	if err != nil {
		panic(err)
	}
	fmt.Println(string(b))
}
```

When [run](/play/p/8wg09vDeNN6), this once again outputs `null`:

```
[{"Name":"Oliver","Nicknames":["Ollie","Olliepop"]},{"Name":"Remi","Nicknames":null}]
```

The [DefaultOptionsV1](/pkg/encoding/json#DefaultOptionsV1) documentation lists the full set of options used for v1 compatibility.
Later options override earlier options, so you can use this list to enable v2 behaviors one at a time.

---
Source: The Go project, https://go.dev/doc/jsonv2-migration. Licence: BSD 3-Clause, text CC BY 4.0.
