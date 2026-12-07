# Motion

Motion in NativeCompute apps confirms that something happened. On the Mesh branch it is quiet: 100 to 200 ms, ease-out, and nothing bounces. The mesh never moves.

![Motion](shots/motion-dark.png)

## Durations

| Token | Rust | CSS | Use |
|---|---|---|---|
| fast, 100 ms | `tokens::MOTION_FAST` | `--m-100` | Colour changes on small controls, press states. |
| quick, 150 ms | `tokens::MOTION_QUICK` | `--m-150` | Tabs and segments changing, toasts leaving, borders on hover. |
| base, 200 ms | `tokens::MOTION_BASE` | `--m-200` | Tooltips, menus opening, toasts arriving. |
| slow, 300 ms | `tokens::MOTION_SLOW` | `--m-300` | Windows and trays opening, page transitions. |
| hover, 150 ms | `tokens::MOTION_HOVER`, `anim::HOVER` | n/a | Hover fills on rows, menu items, dropdowns and icon buttons. |
| press, 100 ms | `tokens::MOTION_PRESS` | n/a | The 1px downward nudge on a pressed button (`ui::nudge`). |
| toast in and out, 200 and 300 ms | `tokens::MOTION_TOAST_IN`, `MOTION_TOAST_OUT` | n/a | Notices rising in and dropping out. |
| spin, 0.8 s | `tokens::MOTION_SPIN` | n/a | One turn of the busy spinner. |
| blink, 1.1 s | `tokens::MOTION_BLINK` | n/a | The caret. |

Nothing runs longer than 300 ms, except:
- the splash: it holds for 1.55 s, or until the update check comes back (5 s at most), then fades over 0.4 s; a click skips it. When an update is out it waits for a choice instead;
- a page-load reveal on the web, up to 600 ms;
- continuous indicators (the spinner) while work is running.

## Easing

- **Ease-out** for everything that arrives: `cubic-bezier(0.16, 1, 0.3, 1)` (`--ease-out`, `tokens::EASE_OUT`). Fast start, long settle.
- **Ease-in** for things that leave: `cubic-bezier(0.7, 0, 0.84, 0)` (`--ease-in`, `tokens::EASE_IN`).
- In egui, `anim::ease` gives a smootherstep curve for on/off states, and `anim::glide` gives an exponential ease-out for moving to a new value. `ui::wipe` is still there for custom fills and applies the exponential ease-out itself.

## The drivers

```rust
let hot = anim::ease(ui.ctx(), resp.id, resp.hovered(), anim::HOVER);
let open = anim::ease(ctx, "sort-menu", self.open, tokens::MOTION_BASE);
let x = anim::glide(ctx, "rail-x", target_x, tokens::MOTION_SLOW);
let v = anim::to(ctx, "level", self.level, tokens::MOTION_QUICK);
```

| Function | Gives | Use |
|---|---|---|
| `anim::ease(ctx, id, on, secs)` | 0 to 1, eased | Hover, open and closed, selected. |
| `anim::to(ctx, id, target, secs)` | Linear approach to a value | Numbers that change often, such as a slider fill. |
| `anim::glide(ctx, id, target, secs)` | Ease-out approach to a value | Positions: a moving indicator, a panel sliding in. |
| `anim::clock(ctx)` | Seconds since start | Continuous indicators. |
| `anim::breathe(ctx, period)` | 0 to 1 and back | A live dot or a waiting state. Sparingly. |
| `anim::keep_going(ctx)` | Asks for the next frame | Call while something continuous is on screen. |

`anim::pop`, `anim::ease_out_back`, `anim::spring_to`, `anim::bounce_in` and `anim::ease_out_elastic` stay for NativeDraft, which builds from `main`. Nothing on the Mesh branch uses an overshoot; do not use them.

## What moves

| Event | Motion |
|---|---|
| Hover on a button | The fill cross-fades to its hover colour (150 ms). |
| Press on a button | It moves down 1px (100 ms). |
| Hover on a row, nav link or menu item | The `hover` fill fades in (150 ms). Cards have no shadow, so nothing lifts. |
| Tab or segment change | The selected fill fades across (150 ms). |
| Settings window | The scrim fades in and the window grows from 97% to 100% while it fades in (300 ms). |
| Notice | Rises 8px and fades in at the bottom right (200 ms, ease-out), stacks upward, leaves on its own after a few seconds and drops 6px as it fades (300 ms). |
| Confirmation | Grows from 97% to 100% at the centre while it fades in (200 ms) over a scrim. |
| Dialog and palette | The scrim and the box fade in (150 ms). |
| Busy button and the updater's current step | The spinner turns, the only looping motion. |
| Splash | The name drifts 10 px into place over 550 ms, the progress line fills, then the card fades. |
| Web header, tooltip and page change | The web keeps the v0.5.1 motion on this branch: a frosted header pill, tooltips that rise 4 px (200 ms), and a 300 ms cross-fade between pages. |

Only transform and opacity animate on the web. Never animate layout, colour on large areas, blur, or the mesh.

## Turning it off

- The desktop Settings → Appearance → Animations switch calls `anim::set_enabled(false)`. Every driver above then returns its end value at once, and the splash is skipped. Code that animates by hand must check `anim::enabled()`.
- On the web, `prefers-reduced-motion: reduce` turns transitions and view transitions off in `ncf.css`, and `NCF.reduceMotion` tells your scripts.
