package tui

import (
	"encoding/json"
	"errors"
	"image"
	"image/color"
	"image/draw"
	"image/png"
	"os"
	"path/filepath"
	"strings"
	"testing"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/x/ansi"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
)

type fake struct {
	method    string
	params    map[string]any
	reply     string
	err       error
	cancelled bool
}

func (f *fake) Call(m string, p map[string]any, _ func(engine.Event)) (json.RawMessage, error) {
	f.method, f.params = m, p
	return json.RawMessage(f.reply), f.err
}
func (f *fake) Cancel() { f.cancelled = true }

