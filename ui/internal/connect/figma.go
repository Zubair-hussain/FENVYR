package connect

import (
	"context"
	"errors"
	"fmt"
	"net/url"
	"regexp"
	"slices"
	"strings"
)

var figmaAPI = "https://api.figma.com/v1"

var figma = &Service{
	Name: "figma", Title: "Figma", About: "Reads a design: layers, colours, fonts and texts, and saves a picture of a frame", Args: "link to a file or frame",
	How: "In Figma, open Settings, then Security, and generate a personal access token that may read file content.", Link: "https://www.figma.com/settings",
	Fields: []Field{{"key", "Personal access token", true}}, env: "FIGMA_TOKEN",
	connect: func(ctx context.Context, _ *Hub, with map[string]string, tell func(string)) error {
		tell("checking the token")
		// A file that does not exist: a good token gets "not found", a bad one is refused.
		res, err := fetch(ctx, "Figma", "GET", figmaAPI+"/files/fenvyr?depth=1", map[string]string{"X-Figma-Token": with["key"]}, nil)
		if err != nil && !strings.Contains(err.Error(), "cannot find it") {
			return err
		}
		if res != nil {
			res.Body.Close()
		}
		return nil
	},
}

type figmaNode struct {
	ID, Name, Type, Characters, LayoutMode string
	ItemSpacing, CornerRadius              float64
	Visible                                *bool
	Children                               []figmaNode
	Box                                    *struct{ Width, Height float64 } `json:"absoluteBoundingBox"`
	Style                                  *struct {
		FontFamily           string
		FontWeight, FontSize float64
	}
	Fills []struct {
		Type    string
		Visible *bool
		Color   *struct{ R, G, B float64 }
	}
}

var figmaLink = regexp.MustCompile(`^https://(?:www\.)?figma\.com/(?:file|design|proto|board|slides|make)/([A-Za-z0-9]+)(?:/branch/([A-Za-z0-9]+))?`)

// figmaPlace finds the file and the frame in a link.
func figmaPlace(text string) (file, node string, err error) {
	text = strings.Trim(strings.TrimSpace(text), "<>\"'")
	m := figmaLink.FindStringSubmatch(text)
	u, bad := url.Parse(text)
	if m == nil || bad != nil {
		return "", "", errors.New("paste the link of a Figma file or frame, such as https://www.figma.com/design/...")
	}
	file = m[1]
	if m[2] != "" {
		file = m[2]
	}
	node = strings.ReplaceAll(u.Query().Get("node-id"), "-", ":")
	if node != "" && !regexp.MustCompile(`^[A-Za-z0-9:;]+$`).MatchString(node) {
		return "", "", errors.New("the frame in this link cannot be read")
	}
	return file, node, nil
}

func readFigma(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	file, id, err := figmaPlace(text)
	if err != nil {
		return result{}, err
	}
	head := map[string]string{"X-Figma-Token": keys(figma)["key"]}
	emit("progress", "reading the design")
	if id == "" {
		var f struct {
			Name     string
			Document figmaNode
		}
		if err := getJSON(ctx, "Figma", figmaAPI+"/files/"+file+"?depth=2", head, &f); err != nil {
			return result{}, err
		}
		var b strings.Builder
		fmt.Fprintf(&b, "### %s\n\n%d pages.\n", f.Name, len(f.Document.Children))
		for _, p := range f.Document.Children {
			fmt.Fprintf(&b, "\n**%s**\n\n", p.Name)
			for i, c := range p.Children {
				if i == 40 {
					fmt.Fprintf(&b, "- and %d more\n", len(p.Children)-i)
					break
				}
				fmt.Fprintf(&b, "- %s%s\n", c.Name, c.size())
			}
		}
		b.WriteString("\nSelect a frame in Figma, copy its link, and give me that to see its layers, colours and texts.")
		return result{Answer: b.String()}, nil
	}
	var f struct {
		Name  string
		Nodes map[string]*struct{ Document figmaNode }
	}
	if err := getJSON(ctx, "Figma", figmaAPI+"/files/"+file+"/nodes?ids="+url.QueryEscape(id), head, &f); err != nil {
		return result{}, err
	}
	n := f.Nodes[id]
	if n == nil {
		return result{}, errors.New("this frame is not in the file any more")
	}
	r := result{Answer: n.Document.describe(f.Name)}
	emit("progress", "saving a picture of it")
	var pictures struct{ Images map[string]string }
	err = getJSON(ctx, "Figma", figmaAPI+"/images/"+file+"?format=png&scale=2&ids="+url.QueryEscape(id), head, &pictures)
	if err == nil && pictures.Images[id] != "" {
		r.Name, r.File, err = keep(ctx, "Figma", pictures.Images[id], "figma")
	}
	if err != nil {
		r.Answer += "\n\nThe picture could not be saved: " + err.Error()
	} else if r.File != "" {
		r.Answer += "\n\nSaved as `" + r.File + "`"
	}
	return r, nil
}

func (n figmaNode) size() string {
	if n.Box == nil {
		return ""
	}
	return fmt.Sprintf(", %.0f x %.0f", n.Box.Width, n.Box.Height)
}

// describe writes down what a developer needs to build a frame.
func (n figmaNode) describe(file string) string {
	var layers, texts strings.Builder
	colours, fonts := map[string]int{}, map[string]int{}
	shown, more, words := 0, 0, 0
	var walk func(figmaNode, int)
	walk = func(n figmaNode, deep int) {
		if n.Visible != nil && !*n.Visible {
			return
		}
		for _, f := range n.Fills {
			if f.Type == "SOLID" && f.Color != nil && (f.Visible == nil || *f.Visible) {
				colours[fmt.Sprintf("#%02x%02x%02x", int(f.Color.R*255+.5), int(f.Color.G*255+.5), int(f.Color.B*255+.5))]++
			}
		}
		if s := n.Style; s != nil && s.FontFamily != "" {
			fonts[fmt.Sprintf("%s %.0f, %.0f px", s.FontFamily, s.FontWeight, s.FontSize)]++
		}
		if t := strings.Join(strings.Fields(n.Characters), " "); t != "" && words < 60 {
			fmt.Fprintf(&texts, "- %s\n", t)
			words++
		}
		if shown < 80 {
			shown++
			line := strings.ToLower(strings.ReplaceAll(n.Type, "_", " ")) + " \"" + n.Name + "\"" + n.size()
			if n.LayoutMode != "" && n.LayoutMode != "NONE" {
				line += fmt.Sprintf(", %s with gap %.0f", strings.ToLower(n.LayoutMode), n.ItemSpacing)
			}
			if n.CornerRadius > 0 {
				line += fmt.Sprintf(", corners %.0f", n.CornerRadius)
			}
			layers.WriteString(strings.Repeat("  ", deep) + strings.ReplaceAll(line, "`", "'") + "\n")
		} else {
			more++
		}
		for _, c := range n.Children {
			walk(c, deep+1)
		}
	}
	walk(n, 0)
	if more > 0 {
		fmt.Fprintf(&layers, "and %d more\n", more)
	}
	out := fmt.Sprintf("### %s\n\nFrom %s%s\n\n**Layers**\n\n```text\n%s```\n", n.Name, file, n.size(), layers.String())
	if len(colours) > 0 {
		out += "\n**Colours**\n\n" + often(colours, 12)
	}
	if len(fonts) > 0 {
		out += "\n**Fonts**\n\n" + often(fonts, 12)
	}
	if words > 0 {
		out += "\n**Texts**\n\n" + texts.String()
	}
	return strings.TrimRight(out, "\n")
}

// often lists the most used first.
func often(count map[string]int, most int) string {
	var all []string
	for k := range count {
		all = append(all, k)
	}
	slices.SortFunc(all, func(a, b string) int {
		if d := count[b] - count[a]; d != 0 {
			return d
		}
		return strings.Compare(a, b)
	})
	var b strings.Builder
	for _, k := range all[:min(most, len(all))] {
		fmt.Fprintf(&b, "- `%s`, used %d times\n", k, count[k])
	}
	return strings.ReplaceAll(b.String(), "used 1 times", "used once")
}
