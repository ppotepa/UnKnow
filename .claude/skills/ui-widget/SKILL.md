---
name: ui-widget
description: Add or change one widget of the game's side or world overlay. Use it for one widget, not for the look of all widgets.
---

# ui-widget: add or change one widget

## When to use it

- You add a widget to the side, or to the world's overlay.
- You change what one widget shows.
- Not for the look of all widgets. That is the theme and the painter in `lib.rs`.

## Where the code is

- The prototype is `spikes/ui-pane`, crate `pane`. It is not yet a crate of the workspace.
- Its paths will change when it is promoted. Check that these files still exist: `model.rs`, `widgets.rs`, `layout.rs`, `lib.rs`.

## Steps

1. **Model** (`spikes/ui-pane/src/model.rs`): add a plain struct with the words the widget shows. Use integers and strings only. No game types, no ids of the world.
2. **Widget** (`widgets.rs`): add one function, `name(ui: &mut Ui, r: Rect, m: &Model, focused: bool) -> Choice`. Wrap the body in `scope(ui, r, focused, ...)`. Draw only inside `r`. Return `Choice::None`, or the choice the player made. Add a `Choice` variant only if none fits. A widget that never takes keys passes `false`, as `status` does.
3. **Smallest size** (`widgets.rs`): add an arm to `smallest`, and add the id to the list in `smallest_all`.
4. **Place it** (`layout.rs`, `DEFAULT`): add the widget's line to the table, with its length (`N`, `Npx` or `Nl`). A side widget also needs a field in `Side`, a call in `side()`, and its id as `has_keys` when it has the keys. An overlay widget is drawn by its caller, with the rectangle the table gives.
5. **Tests** (the `tests` module of `widgets.rs`):
   - Add the id to `IDS`, and raise the array's length to match. Add an arm to `draw`. Then `nothing_is_drawn_outside_the_rectangle` and `the_same_input_gives_the_same_picture` cover it.
   - Add a `<name>_smallest_is_honest` test. It checks, with `font.measure`, `fit` and `wrap2`, that every text fits at the smallest size.
   - Keep `side_leaves_the_world_alone` and `choices_come_back` passing. Add a case if the widget takes keys.
6. **Pictures**: use the `ui-shot` skill at 960x540 and 640x480, with `-Proto -Size WxH`. Read each PNG file. The widgets of the new layout are in the pictures `mock-walk`, `mock-talk` and `mock-board`. If the widget shows in none of them, run `ui-mock.exe` with the state, tab or keys that show it (see the `ui-shot` skill), and say in the report which command made the picture.
7. **Checklist**: run the `ui-review` checklist on the pictures before you report.

## Rules a widget keeps

- Integers only. No hash maps, no clock, no files, no threads.
- Measure every text with the font. Wrap it, or shorten it with a `..` mark (as `fit` does). Never let text run past its box.
- In a list, draw whole rows only. Show `+N more` for the rows left out, as `page` does.
- Show only what the character has seen, heard or read (decision 37 in `docs/FOUNDATION.md`). No number or state of another person or of the town.
- Use English text taken from the game. Invent no text.
- One widget has the keys at a time. The caller passes `focused`. The widget never decides it.

## Building

- C: is full. Before any cargo command, set `$env:CARGO_TARGET_DIR` to a folder under `D:\Temp`.
- Test: `cargo test --release --lib --manifest-path D:\Git\uknown\spikes\ui-pane\Cargo.toml`

## Report

- The function and the model you added, by name.
- The test result, as the command printed it.
- The pictures you read, with their sizes.
- Each checklist item that failed, and where in the picture it is.
