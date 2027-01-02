package connect

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"html"
	"net/url"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"time"
)

var slackAPI = "https://slack.com/api"

var slack = &Service{
	Name: "slack", Title: "Slack", About: "Lists your channels, and reads the latest messages of one", Args: "[#channel | link to a channel]",
	How:  "Make an app for your own workspace. Under OAuth & Permissions, add these user token scopes: channels:read, channels:history, groups:read, groups:history, users:read. Install it, and copy the user token. Direct messages are never read.",
	Link: "https://api.slack.com/apps", Fields: []Field{{"key", "User token, starts with xoxp", true}}, env: "SLACK_TOKEN",
	connect: func(ctx context.Context, _ *Hub, with map[string]string, tell func(string)) error {
		tell("checking the token")
		return slackCall(ctx, with["key"], "auth.test", nil, &struct{}{})
	},
}

// slackCall asks Slack, which reports most errors inside a good answer.
func slackCall(ctx context.Context, key, method string, with url.Values, out any) error {
	var raw json.RawMessage
	if err := getJSON(ctx, "Slack", slackAPI+"/"+method+"?"+with.Encode(), bearer(key), &raw); err != nil {
		return err
	}
	var said struct {
		OK            bool
		Error, Needed string
	}
	if err := json.Unmarshal(raw, &said); err != nil {
		return fmt.Errorf("Slack sent something that cannot be read: %w", err)
	}
	if said.OK {
		return json.Unmarshal(raw, out)
	}
	switch said.Error {
	case "invalid_auth", "not_authed", "account_inactive", "token_revoked", "token_expired":
		return refused("Slack", 401, said.Error)
	case "missing_scope":
		return fmt.Errorf("the Slack app lacks a permission: %s. Add it under OAuth & Permissions, install the app again, and connect with its new token", said.Needed)
	case "channel_not_found", "not_in_channel":
		return errors.New("Slack cannot find this channel, or you are not in it")
	case "ratelimited":
		return refused("Slack", 429, "")
	}
	return fmt.Errorf("Slack answered: %s", said.Error)
}

type slackChannel struct {
	ID, Name string
	Member   bool `json:"is_member"`
	Private  bool `json:"is_private"`
	Topic    struct{ Value string }
}

// channels goes through the channels until the function has seen enough.
func channels(ctx context.Context, key string, each func(slackChannel) bool) error {
	with := url.Values{"types": {"public_channel,private_channel"}, "exclude_archived": {"true"}, "limit": {"200"}}
	for range 20 {
		var got struct {
			Channels []slackChannel
			Meta     struct {
				Next string `json:"next_cursor"`
			} `json:"response_metadata"`
		}
		if err := slackCall(ctx, key, "conversations.list", with, &got); err != nil {
			return err
		}
		for _, c := range got.Channels {
			if each(c) {
				return nil
			}
		}
		if got.Meta.Next == "" {
			return nil
		}
		with.Set("cursor", got.Meta.Next)
	}
	return nil
}

var (
	slackLink  = regexp.MustCompile(`^https://[\w.-]+\.slack\.com/archives/([CG][A-Z0-9]+)`)
	slackMark  = regexp.MustCompile(`<([^<>]+)>`)
	slackShown = []string{"", "bot_message", "file_share", "me_message", "thread_broadcast"}
)

func useSlack(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	key := keys(slack)["key"]
	if text == "" {
		emit("progress", "asking Slack")
		var mine []slackChannel
		if err := channels(ctx, key, func(c slackChannel) bool {
			if c.Member {
				mine = append(mine, c)
			}
			return false
		}); err != nil {
			return result{}, err
		}
		slices.SortFunc(mine, func(a, b slackChannel) int { return strings.Compare(a.Name, b.Name) })
		var b strings.Builder
		b.WriteString("### Your channels\n\n")
		for _, c := range mine {
			fmt.Fprintf(&b, "- #%s", label(c.Name))
			if c.Private {
				b.WriteString(", private")
			}
			if c.Topic.Value != "" {
				b.WriteString(": " + label(html.UnescapeString(c.Topic.Value)))
			}
			b.WriteString("\n")
		}
		if len(mine) == 0 {
			b.WriteString("You are in no channel.\n")
		}
		b.WriteString("\nTo read the latest messages of one, use: `/slack #name`")
		return result{Answer: b.String()}, nil
	}
	id, name := "", ""
	if m := slackLink.FindStringSubmatch(text); m != nil {
		id = m[1]
	} else {
		name = strings.ToLower(strings.TrimPrefix(text, "#"))
		if name == "" || strings.ContainsAny(name, " /") {
			return result{}, errors.New("name one channel, such as: /slack #general")
		}
		emit("progress", "looking for #"+name)
		if err := channels(ctx, key, func(c slackChannel) bool {
			if c.Name == name {
				id = c.ID
			}
			return id != ""
		}); err != nil {
			return result{}, err
		}
		if id == "" {
			return result{}, fmt.Errorf("there is no channel #%s that you can see", name)
		}
	}
	emit("progress", "reading the latest messages")
	var got struct {
		Messages []struct {
			Text, User, Username, Subtype, TS string
			Replies                           int `json:"reply_count"`
		}
	}
	if err := slackCall(ctx, key, "conversations.history", url.Values{"channel": {id}, "limit": {"40"}}, &got); err != nil {
		return result{}, err
	}
	// Slack gives IDs in place of names. One that cannot be looked up stays.
	names := map[string]string{}
	who := func(id string) string {
		if n, ok := names[id]; ok || len(names) >= 40 {
			if !ok {
				return id
			}
			return n
		}
		var u struct {
			User struct {
				Name    string
				Real    string `json:"real_name"`
				Profile struct {
					Display string `json:"display_name"`
				}
			}
		}
		names[id] = id
		if slackCall(ctx, key, "users.info", url.Values{"user": {id}}, &u) == nil {
			for _, n := range []string{u.User.Name, u.User.Real, u.User.Profile.Display} {
				if n != "" {
					names[id] = n
				}
			}
		}
		return names[id]
	}
	var b strings.Builder
	if name == "" {
		b.WriteString("### Latest messages\n\n")
	} else {
		fmt.Fprintf(&b, "### Latest messages in #%s\n\n", label(name))
	}
	slices.Reverse(got.Messages) // the newest come first
	shown := 0
	for _, m := range got.Messages {
		if !slices.Contains(slackShown, m.Subtype) || strings.TrimSpace(m.Text) == "" {
			continue
		}
		shown++
		author := m.Username
		if m.User != "" {
			author = who(m.User)
		}
		if author == "" {
			author = "an app"
		}
		seconds, _ := strconv.ParseFloat(m.TS, 64)
		fmt.Fprintf(&b, "**%s**, %s\n\n%s\n\n", label(author), time.Unix(int64(seconds), 0).Format("2 Jan 2006, 15:04"), cut(slackText(m.Text, who), 3000))
		if m.Replies > 0 {
			fmt.Fprintf(&b, "Replies: %d\n\n", m.Replies)
		}
	}
	if shown == 0 {
		b.WriteString("There are no messages.")
	}
	return result{Answer: strings.TrimSpace(b.String())}, ctx.Err()
}

// slackText turns Slack's own marks for people, channels and links into Markdown.
func slackText(t string, who func(string) string) string {
	t = slackMark.ReplaceAllStringFunc(t, func(s string) string {
		to, shown, _ := strings.Cut(s[1:len(s)-1], "|")
		switch {
		case strings.HasPrefix(to, "@"):
			if shown == "" {
				shown = who(to[1:])
			}
			return "@" + label(shown)
		case strings.HasPrefix(to, "#"), strings.HasPrefix(to, "!"):
			if shown == "" {
				shown = to[1:]
			}
			return string("#@"[strings.Index("#!", to[:1])]) + label(strings.TrimLeft(shown, "@#"))
		case shown != "" && shown != to:
			return linked(shown, to)
		}
		return to
	})
	return html.UnescapeString(t)
}
