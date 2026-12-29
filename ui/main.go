// Fenvyr: fix code, draw pictures and make videos with models on your own computer.
package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"regexp"
	"runtime"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/tui"
	"github.com/Zubair-hussain/fenvyr/ui/internal/webapp"
)

const usage = `Fenvyr

  fenvyr [FOLDER]            open the terminal interface
  fenvyr app [FOLDER]        open the app window
  fenvyr COMMAND ...         run one command, for scripts and CI

