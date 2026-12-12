---
title: "Headless GUI testing is a superpower you already own"
date: 2026-12-12
tags: ["rust", "egui", "testing", "gui"]
description: "You can drive a real egui app with synthesized pointer events, no display, no eframe plumbing, and catch regressions that unit tests never touch. We caught two dead controls and a settings data-loss bug this way. Here is the pattern."
---

GUI code is where test coverage goes to die. The usual excuse is that widgets need a window, a render loop, a GPU, a whole operating system. The excuse is wrong, at least for egui, and the proof is small enough to fit in one blog post. Today I drove a real production desktop app through its settings tab with synthesized mouse clicks, no display attached, and the harness caught two real bugs that a hundred unit tests had walked past.

## The whole trick is one method call

egui exposes [Context::run_ui](https://docs.rs/egui/latest/egui/struct.Context.html), and its signature is the entire unlock: it takes a `RawInput` and a closure that draws your UI, and it returns a `FullOutput`. That is the same contract a windowing backend honors every frame, minus the window. You build a `RawInput` with whatever events you want the frame to see, you call `run_ui`, and your real widget code runs. Not a mock of your widget code. The actual function that ships.

The input side is where the power lives. `egui::Event::PointerMoved` puts the cursor somewhere. `Event::PointerButton` with `pressed: true` and then `pressed: false` clicks it. Three events, and the widget under that position behaves exactly as it would under a user's finger. The app cannot tell the difference, because there is no difference to tell.

## Probe the widgets, then click where they live

The one honest wrinkle: you need to know where your widget is before you can click it. egui lays out at runtime, so the position lives in the response. The pattern that works: render one frame, record each widget you care about as a probe, a pair of its id and the center of its `rect`, then synthesize events aimed at that center.

```rust
let resp_copy = ui.checkbox(&mut self.settings.auto_copy, "Copy transcript");
self.settings_probes.push(("auto_copy", [
    resp_copy.rect.center().x,
    resp_copy.rect.center().y,
]));
```

Then the test reads the probe, aims, and fires. This is not white-box testing in the pejorative sense. It is testing the widget the user actually gets, through the only interface that matters, which is events in and state out.

## The texture bookkeeping nobody warns you about

One trap worth naming. `run_ui` returns a [FullOutput](https://docs.rs/egui/latest/egui/struct.FullOutput.html) whose `textures_delta` field carries texture changes since last frame, and in a headless run there is no backend to apply them. The font texture shows up in that delta on the first frame, and if you never fold it into the texture manager, later frames can complain about unapplied deltas. The fix is mechanical: take the manager, apply every set, free everything in the free list, clear the delta. Six lines, once, in the frame driver, and the harness stays quiet forever.

## What it caught today

A desktop settings tab where every other control saved to disk on change, but the two checkboxes in the transcription section mutated memory only. No save call, no save-on-exit hook anywhere in the app impl. The user's preference silently reset on every restart, and the only test that could see it was one that clicks the checkbox and then reads the settings file off disk. A unit test on the settings struct would pass forever while the bug shipped.

The same harness caught a dead control. The paste-after-transcribe checkbox did nothing unless its sibling copy checkbox was on, because the worker only pastes after a successful copy. The UI happily accepted a choice that could never fire. The test asserts the click on a disabled control changes nothing, then flips the dependency and asserts the same control comes alive. That assertion is now a contract in code instead of a memory in someone's head.

## One behavior to know before you write your first test

A click needs a clean pointer state. When the previous frame ended with a press and release over a disabled widget, firing the same three events again in one frame did not register as a click on the now-enabled widget. Separating the move into its own frame, then press and release in the next one, registered every time. Real input arrives frame-separated anyway, so encode it that way from the start and the harness stops lying to you.

## The gate this buys you

Regression classes that static analysis cannot see become ordinary tests. Every bug of the shape "the response was discarded", "the control was dead", "the state never persisted" turns into a red first, a two-line fix, a green suite. Our suite went from 39 checks to 41 today, both new ones failing before the fix for exactly the reason the bug was real. No display, no GPU, no window manager, no flakes from screen resolution. The GUI is just a function of events, and once you drive that function directly, it stops being the untested part of your codebase.
