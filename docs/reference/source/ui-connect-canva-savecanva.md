# saveCanva in ui/internal/connect/canva.go

[Documentation](../README.md) · Source reference

## Signature

```
func saveCanva(ctx context.Context, head map[string]string, id string, film bool, emit func(string, any)) (result, error)
```

## Source

```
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
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)

[ui/internal/connect/canva.go, lines 192 to 239](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go#L192-L239)

## See also

- [ui/internal/connect/canva.go](../source/ui-connect-canva.md)
