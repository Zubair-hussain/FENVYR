# TestLinksInAnArchiveAreRefused in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestLinksInAnArchiveAreRefused(t *testing.T)
```

## Source

```
func TestLinksInAnArchiveAreRefused(t *testing.T) {
	if untar(tarball(map[string]string{"fenvyr": "/etc/passwd"}, tar.TypeSymlink), t.TempDir()) == nil {
		t.Error("a link was unpacked")
	}
	dir := t.TempDir()
	if err := untar(tarball(whole(), tar.TypeReg), dir); err != nil || read(dir, "plugins/seo.json") != "new" {
		t.Error(err)
	}
}
```

[ui/internal/update/update_test.go, lines 172 to 180](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L172-L180)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
