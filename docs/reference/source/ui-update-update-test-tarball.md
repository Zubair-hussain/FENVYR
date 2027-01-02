# tarball in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func tarball(files map[string]string, kind byte) []byte
```

## Source

```
func tarball(files map[string]string, kind byte) []byte {
	var b bytes.Buffer
	g := gzip.NewWriter(&b)
	w := tar.NewWriter(g)
	for n, s := range files {
		h := &tar.Header{Name: n, Mode: 0o755, Typeflag: kind}
		if kind == tar.TypeReg {
			h.Size = int64(len(s))
		} else {
			h.Linkname = s
		}
		_ = w.WriteHeader(h)
		if kind == tar.TypeReg {
			_, _ = w.Write([]byte(s))
		}
	}
	_ = w.Close()
	_ = g.Close()
	return b.Bytes()
}
```

## Called from

- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update_test.go, lines 59 to 78](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L59-L78)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
