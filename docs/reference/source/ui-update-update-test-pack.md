# pack in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

pack makes an archive in the form of this system.

## Signature

```
func pack(t *testing.T, files map[string]string) []byte
```

## Source

```
func pack(t *testing.T, files map[string]string) []byte {
	t.Helper()
	var b bytes.Buffer
	if runtime.GOOS == "windows" {
		z := zip.NewWriter(&b)
		for n, s := range files {
			w, err := z.Create(n)
			if err != nil {
				t.Fatal(err)
			}
			_, _ = w.Write([]byte(s))
		}
		_ = z.Close()
		return b.Bytes()
	}
	return tarball(files, tar.TypeReg)
}
```

[ui/internal/update/update_test.go, lines 41 to 57](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L41-L57)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
