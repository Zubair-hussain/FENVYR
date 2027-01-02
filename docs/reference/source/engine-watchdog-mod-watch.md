# watch in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn watch()
```

## Source

```
fn watch() {
    let mut meter = Meter::new();
    let (mut hot, mut full, mut empty) = (Breaker::new(3), Breaker::new(4), Breaker::new(3));
    let (mut pace, mut cpu_pace) = (None::<gpu::Pace>, None::<gpu::Pace>);
    let (mut known, mut over) = (None, None);
    let (mut last, mut last_limits) = (Instant::now(), Instant::now());
    loop {
        let busy: Vec<Arc<Watched>> = lock(&DOG.watched).iter().filter(|w| w.works()).cloned().collect();
        let heavy = busy.iter().any(|w| w.kind.private());
        DOG.working.store(heavy, Relaxed);
        if !heavy { pace = None; known = None; over = None; }
        if busy.is_empty() { cpu_pace = None; std::thread::park_timeout(Duration::from_secs(1)); } else {
            let l = limits();
            let rest_gpu = if heavy { pace.get_or_insert_with(|| gpu::Pace::new(l.battery(false).gpu)).rest(over) } else { 0.0 };
            let rest_cpu = cpu_pace.as_ref().map_or(0.0, |p| p.rest(None));
            let breaks: Vec<(f32, &Watched)> = busy.iter().map(|w| (if w.kind.private() { rest_gpu.max(rest_cpu) } else { rest_cpu }, &**w)).collect();
            let rest = breaks.iter().map(|b| b.0).fold(0.0, f32::max);
            if rest > 0.02 {
                let now = Instant::now();
                let paused: Vec<Paused> = breaks.iter().filter(|b| b.0 > 0.02 && b.1.program.pause()).map(|b| Paused(b.1)).collect();
                sleep(CYCLE.mul_f32(rest));
                for p in &paused { lock(&p.0.seen).rested += now.elapsed(); p.0.rested_ms.fetch_add(now.elapsed().as_millis() as u64, Relaxed); }
            }
            sleep(CYCLE.mul_f32(1.0 - rest));
        }
        if last.elapsed() < Duration::from_millis(900) { continue; }
        last = Instant::now();

        // The limits may have been changed in another window.
        if last_limits.elapsed() > Duration::from_secs(5) { last_limits = last; *lock(&DOG.limits) = Limits::load(); }
        let (on_battery, _) = if busy.is_empty() { computer::battery() } else { (false, None) };
        let mut r = if busy.is_empty() { Reading { on_battery, ..Reading::default() } } else { computer::rest_of(&gallery()) };
        let l = limits().battery(r.on_battery);
        if let (true, Some((at, load, heat))) = (heavy, *lock(&DOG.graphics)) { if at.elapsed() < Duration::from_secs(5) {
            (r.gpu, r.gpu_heat) = (load, heat);
            if let (Some(load), Some(p), true) = (load, &mut pace, known != Some(at)) { p.measured(load, l.gpu); }
            known = Some(at);
        } }
        over = heat::over(&r, &l);
        if let Some((all, ours)) = meter.read() {
            r.cpu = Some(all);
            if computer::LIMITS_PROCESSOR {
                let share = cpu::share(l.cpu, all.saturating_sub(ours), over.is_some());
                if share.abs_diff(DOG.cap.load(Relaxed)) > 3 && computer::limit_processor(share) { DOG.cap.store(share, Relaxed); }
            } else if !busy.is_empty() {
                // Cores are limited already, so a break is only needed when measured.
                cpu_pace.get_or_insert_with(|| gpu::Pace::only_when_needed()).measured(all, l.cpu);
            }
        }
        for w in &busy { note(w, &r); }

        let too_hot = hot.open(heat::judge(&r, &l).0);
        let no_memory = full.open(memory::judge(&r).0);
        let no_battery = empty.open(battery::must_stop(&r));
        for w in &busy {
            let why = if w.kind.private() && network::leaves(&w.program.connections()) { Some((network::NAME, None, "the program tried to reach another computer. Nothing of yours may leave this one")) }
                else if too_hot { Some((heat::NAME, heat::hottest(&r), "the computer became too hot. Let it cool down, and check that air can reach the fan")) }
                else if no_memory { Some((memory::NAME, r.memory_free, "the memory was almost full. Close other programs and try again")) }
                else if no_battery && w.kind == Kind::Draw { Some((battery::NAME, r.battery, "the battery is almost empty. Connect the charger and try again")) }
                else { None };
// … 4 more lines
```

[engine/src/watchdog/mod.rs, lines 182 to 245](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L182-L245)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
