package tui

import (
	"fmt"
	"image"
	_ "image/jpeg" // pictures can be edited from JPEG files
	_ "image/png"
	"os"
	"strings"
)

// picture draws a file with coloured half blocks: each character shows two
// pixels, one above the other. It returns "" when the file cannot be read.
func picture(path string, cols, rows int) string {
	f, err := os.Open(path)
	if err != nil {
		return ""
	}
	defer f.Close()
	img, _, err := image.Decode(f)
	if err != nil {
		return ""
	}
	b := img.Bounds()
	w, h := cols, cols*b.Dy()/max(b.Dx(), 1)
