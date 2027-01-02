package connect

import (
	"context"
	"crypto/rand"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"net"
	"net/http"
	"net/url"
	"regexp"
	"strconv"
	"strings"
	"sync"
	"time"
)

var (
	canvaAPI    = "https://api.canva.com/rest/v1"
	canvaSignIn = "https://www.canva.com/api/oauth/authorize"
	// Canva sends the browser back here. It is the address in Canva's own guide.
	canvaPort   = "3001"
	canvaPoll   = 2 * time.Second
	canvaScopes = "design:meta:read design:content:read"
)

func canvaBack() string { return "http://127.0.0.1:" + canvaPort + "/oauth/redirect" }

var canva = &Service{
	Name: "canva", Title: "Canva", About: "Finds your designs, and saves one as a picture or a video", Args: "[words | save ID | film ID]",
	How:     "Canva has no personal keys, so you make a small app of your own first. Create it in the Developer Portal, allow design:meta and design:content to be read, and add this redirect URL: http://127.0.0.1:3001/oauth/redirect. Then copy its client ID and secret here. Canva asks you to approve it in your browser.",
	Link:    "https://www.canva.com/developers/apps",
	Fields:  []Field{{"id", "Client ID", false}, {"secret", "Client secret", true}},
	connect: signIntoCanva,
}

func randomText() string {
	b := make([]byte, 48)
	_, _ = rand.Read(b)
	return base64.RawURLEncoding.EncodeToString(b)
}

// signIntoCanva sends the user to Canva and waits for the browser to come back.
func signIntoCanva(ctx context.Context, h *Hub, with map[string]string, tell func(string)) error {
	l, err := net.Listen("tcp", "127.0.0.1:"+canvaPort)
	if err != nil {
		return errors.New("another program uses port " + canvaPort + ", where Canva sends its answer. Close it and try again")
	}
	state, proof := randomText(), randomText()
	sum := sha256.Sum256([]byte(proof))
	type answer struct {
		code string
		err  error
	}
	got := make(chan answer, 1)
	mux := http.NewServeMux()
	mux.HandleFunc("GET /oauth/redirect", func(w http.ResponseWriter, r *http.Request) {
		q := r.URL.Query()
		if subtle.ConstantTimeCompare([]byte(q.Get("state")), []byte(state)) != 1 {
			http.Error(w, "This answer does not belong to your request.", http.StatusForbidden)
			return
		}
		a, say := answer{code: q.Get("code")}, "Canva is connected. You can close this page and go back to Fenvyr."
		if a.code == "" {
			a.err, say = errors.New("Canva was not connected: you did not approve it"), "Canva was not connected. You can close this page."
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte(say))
		select {
		case got <- a:
		default:
		}
	})
	srv := &http.Server{Handler: mux, ReadHeaderTimeout: 5 * time.Second}
	go func() { _ = srv.Serve(l) }()
	defer func() {
		// Lets the last page reach the browser before the server ends.
		end, stop := context.WithTimeout(context.Background(), 2*time.Second)
		defer stop()
		_ = srv.Shutdown(end)
	}()
	page := canvaSignIn + "?" + url.Values{"client_id": {with["id"]}, "response_type": {"code"}, "scope": {canvaScopes}, "redirect_uri": {canvaBack()}, "state": {state},
		"code_challenge": {base64.RawURLEncoding.EncodeToString(sum[:])}, "code_challenge_method": {"S256"}}.Encode()
	tell("waiting for you to approve it in your browser")
	h.open(page)
	select {
	case <-ctx.Done():
		return ctx.Err()
	case <-time.After(5 * time.Minute):
		return errors.New("Canva did not answer within 5 minutes. Try again")
	case a := <-got:
		if a.err != nil {
			return a.err
		}
		return canvaToken(ctx, with, url.Values{"grant_type": {"authorization_code"}, "code": {a.code}, "code_verifier": {proof}, "redirect_uri": {canvaBack()}})
	}
}

// canvaToken gets a new access token and puts it with the other keys.
func canvaToken(ctx context.Context, k map[string]string, form url.Values) error {
	res, err := fetch(ctx, "Canva", http.MethodPost, canvaAPI+"/oauth/token", map[string]string{
		"Authorization": "Basic " + base64.StdEncoding.EncodeToString([]byte(k["id"]+":"+k["secret"])),
		"Content-Type":  "application/x-www-form-urlencoded"}, []byte(form.Encode()))
	if err != nil {
		return err
	}
	var t struct {
		Access  string `json:"access_token"`
		Refresh string `json:"refresh_token"`
		Expires int64  `json:"expires_in"`
	}
	if err := decode("Canva", res, &t); err != nil {
		return err
	}
	if t.Access == "" || t.Refresh == "" {
		return errors.New("Canva did not give access. Connect it again")
	}
	k["access"], k["refresh"], k["until"] = t.Access, t.Refresh, strconv.FormatInt(time.Now().Unix()+t.Expires, 10)
	return nil
}

var canvaMu sync.Mutex

// canvaHead renews the access in time. A refresh token works only once, so the
// new one is saved before anything else happens.
func canvaHead(ctx context.Context) (map[string]string, error) {
	canvaMu.Lock()
	defer canvaMu.Unlock()
	k := keys(canva)
	if k == nil {
		return nil, errors.New("Canva is not connected any more")
	}
	if until, _ := strconv.ParseInt(k["until"], 10, 64); time.Now().Unix() > until-120 {
		if err := canvaToken(ctx, k, url.Values{"grant_type": {"refresh_token"}, "refresh_token": {k["refresh"]}}); err != nil {
			return nil, err
		}
		if err := saveKeys(canva, k); err != nil {
			return nil, err
		}
	}
	return bearer(k["access"]), nil
}

var canvaID = regexp.MustCompile(`^(?:https://www\.canva\.com/design/)?([A-Za-z0-9_-]{6,40})(?:/\S*)?$`)

func useCanva(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	head, err := canvaHead(ctx)
	if err != nil {
		return result{}, err
	}
	what, rest, _ := strings.Cut(text, " ")
	if what == "save" || what == "film" {
		id := canvaID.FindStringSubmatch(strings.TrimSpace(rest))
		if id == nil {
			return result{}, errors.New("name the design by its ID. To see the IDs, use /canva with a few words from its title")
		}
		return saveCanva(ctx, head, id[1], what == "film", emit)
	}
	emit("progress", "looking through your designs")
	q := url.Values{"limit": {"12"}, "sort_by": {"modified_descending"}}
	if text != "" {
		q = url.Values{"limit": {"12"}, "query": {strings.ToValidUTF8(text[:min(len(text), 250)], "")}}
	}
	var found struct {
		Items []struct {
			ID, Title string
			Updated   int64 `json:"updated_at"`
			Pages     int   `json:"page_count"`
		}
	}
	if err := getJSON(ctx, "Canva", canvaAPI+"/designs?"+q.Encode(), head, &found); err != nil {
		return result{}, err
	}
	if len(found.Items) == 0 {
		return result{Answer: "There is no design like that in your Canva account."}, nil
	}
	var b strings.Builder
	for _, d := range found.Items {
		if d.Title == "" {
			d.Title = "Without a title"
		}
		fmt.Fprintf(&b, "- **%s**, changed %s, `%s`\n", strings.ReplaceAll(d.Title, "*", ""), time.Unix(d.Updated, 0).Format("2 January 2006"), d.ID)
	}
	fmt.Fprintf(&b, "\nTo save one as a picture, write `/canva save %s`. For a video, write `/canva film %s`.", found.Items[0].ID, found.Items[0].ID)
	return result{Answer: b.String()}, nil
}

func saveCanva(ctx context.Context, head map[string]string, id string, film bool, emit func(string, any)) (result, error) {
	format := map[string]any{"type": "png", "pages": []int{1}}
	if film {
		format = map[string]any{"type": "mp4", "quality": "horizontal_1080p"}
	}
	body, err := json.Marshal(map[string]any{"design_id": id, "format": format})
	if err != nil {
		return result{}, err
	}
	post := map[string]string{"Authorization": head["Authorization"], "Content-Type": "application/json"}
	res, err := fetch(ctx, "Canva", http.MethodPost, canvaAPI+"/exports", post, body)
	if err != nil {
		return result{}, err
	}
	var job struct {
		Job struct {
			ID, Status string
			URLs       []string
			Error      struct{ Message string }
		}
	}
	if err := decode("Canva", res, &job); err != nil {
		return result{}, err
	}
	emit("progress", "Canva is preparing the file")
	for end := time.Now().Add(10 * time.Minute); job.Job.Status == "in_progress"; {
		if time.Now().After(end) {
			return result{}, errors.New("Canva took longer than 10 minutes. Try again later")
		}
		select {
		case <-ctx.Done():
			return result{}, ctx.Err()
		case <-time.After(canvaPoll):
		}
		if err := getJSON(ctx, "Canva", canvaAPI+"/exports/"+url.PathEscape(job.Job.ID), head, &job); err != nil {
			return result{}, err
		}
	}
	if job.Job.Status != "success" || len(job.Job.URLs) == 0 {
		return result{}, errors.New("Canva could not save this design: " + job.Job.Error.Message)
	}
	emit("progress", "downloading it")
	name, file, err := keep(ctx, "Canva", job.Job.URLs[0], "canva")
	if err != nil {
		return result{}, err
	}
	return result{Answer: "Saved as `" + file + "`", Name: name, File: file}, nil
}
