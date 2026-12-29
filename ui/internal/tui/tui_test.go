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

