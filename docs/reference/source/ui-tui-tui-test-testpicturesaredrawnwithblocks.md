# TestPicturesAreDrawnWithBlocks in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestPicturesAreDrawnWithBlocks(t *testing.T)
```

## Source

```
func TestPicturesAreDrawnWithBlocks(t *testing.T) {
	img := image.NewRGBA(image.Rect(0, 0, 64, 32))
	draw.Draw(img, img.Bounds(), image.NewUniform(color.RGBA{200, 30, 40, 255}), image.Point{}, draw.Src)
	path := filepath.Join(t.TempDir(), "a.png")
	f, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	_ = png.Encode(f, img)
	_ = f.Close()
	got := picture(path, 20, 30)
	if strings.Count(got, "\n") != 5 || !strings.Contains(got, "38;2;200;30;40") {
		t.Errorf("got %q", got)
	}
	if picture(path+"x", 20, 30) != "" {
		t.Error("a missing file must draw nothing")
	}
}
```

[ui/internal/tui/tui_test.go, lines 217 to 234](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L217-L234)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
