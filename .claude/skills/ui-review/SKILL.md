---
name: ui-review
description: Review pictures of the game's interface against a fixed checklist before any change to a screen, widget or layout is reported as done.
---

# ui-review: check the interface before reporting it done

## When to use it

- After any change to a screen, widget or layout.
- Before you report that work as done.

## How to get the pictures

1. Use the `ui-shot` skill. Run `pwsh D:\Git\uknown\.claude\skills\ui-shot\shot.ps1` with the shots that show the change.
2. Take a "before" picture first when the change alters an existing screen.
3. Then read every PNG file with the Read tool and look at it. A path in the script's output is not a check.
4. Take the pictures at every frame size the change claims to support: 960x540 and 640x480 at the least. Pass `-Size`; game shots and prototype shots both take it. The game is always shot with the world and the side (there is no full-screen layout any more).
5. Where the script can switch the palette, take the pictures in more than one palette, including the grey one. Use `-Palette`.
6. Run the same command twice, each time with its own `-Out` folder. Compare the PNG files with `Get-FileHash`.
7. If the script fails, report the text it prints and stop.

## The checklist

Answer each item yes or no for every picture. A no is a failure.

1. Is no text cut off, and does no text run outside its box? Failure: a word or line stops at a box edge or spills past it.
2. Is every row of every list drawn whole? Failure: a row is cut off at an edge.
3. Does nothing overlap? Failure: key hints sit over rows, or a window covers another widget's text.
4. Is every window and tooltip wholly inside the frame? Failure: any part of one is outside the picture.
5. Do the world and the side read as different surfaces, with the side about 40 percent of the width? Failure: no visible edge between them, or the side is well away from 40 percent.
6. Can the selected item, the item that has the keys and the item under the pointer each be told at a glance, and are they different from each other? Failure: two of them look the same, or one is hard to find.
7. Does text have enough contrast against its background in every palette, grey included? Failure: text is hard to read in any palette.
8. Is every action the player can take now shown with its key, by the ring prompt or in the key strip? Failure: an action has no key shown.
9. Does a list that scrolls show that it scrolls? Failure: rows run past the end with no sign that more exist.
10. Is every box sized to what it holds? Failure: a large empty area inside a box.
11. Does the picture show only what the character has seen, heard or read (decision 37 in `docs/FOUNDATION.md`)? Failure: a number or state of the world the character cannot know, or a name not yet learnt.
12. Is all text English, and does it come from the game's state or the documents? Failure: any word that is not English, or text nothing in the game produced.
13. Does the same command give the same picture twice? Failure: the two runs' PNG files differ in hash.

## How to report

- For each picture, give its name, and the sizes and palettes it was checked in.
- Then list only the items that failed. For each, give where in the picture (for example "bottom of the wares list") and what to change.
- If everything passed, say which pictures were looked at, and at which sizes.
- Never report a picture as reviewed unless you read its file.
- Mark any remark about taste as opinion, and keep it apart from the checklist.

## What this skill does not do

- It does not fix code that belongs to another worker. Report the failure and the file, and leave the fix.
- It does not judge taste beyond the checklist.
- It looks at pictures only. It does not check numbers or names against the game state.
- The same-picture check (item 13) runs on one machine. It says nothing about other machines or systems.
