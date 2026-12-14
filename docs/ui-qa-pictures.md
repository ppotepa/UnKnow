# UI QA pictures (Part A of packet QA), 2026-12-14

Taken with `shot.ps1 -Game` at 640x480, 960x540, 1280x720 and 1920x1080, seeds 1 and 2, six shots each (48 pictures). The side starts where the top row takes the colour of the header; the edge was found by scanning that row for the first run of eight header-coloured pixels. At 1920x1080 seed 1 (shop) a brown world tile on the top row matched the header early, so the edge was confirmed on row 10: 1152.

## Ratio

World width over frame width, all 48 pictures: exactly 60.00 percent (edge at 384, 576, 768 and 1152 pixels; difference to six tenths 0 pixels). The ratio holds at every size and both seeds.

## How each was looked at

Every 960x540 and 1920x1080 picture was read one by one. The 640x480 and 1280x720 pictures were read through a sheet (`-Sheet`) per size and seed. Item 13 (same picture twice) was not repeated per picture; `check.ps1` printed "all rows same" for the 960x540 and 640x480 baseline set, and the seed 1 960x540 talk-reply equals the baseline file by hash.

## Checklist table

Items not listed passed. Repeated remarks are given for each picture so a row stands alone.

| Picture | World share | Checklist items failed |
|---|---|---|
| 640x480 seed 1 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. |
| 640x480 seed 1 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. |
| 640x480 seed 1 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. 1/3: the verb row wraps and "Leave" sits on a second line close to the key line. |
| 640x480 seed 1 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. |
| 640x480 seed 1 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. |
| 640x480 seed 1 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. |
| 640x480 seed 2 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 640x480 seed 2 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. |
| 640x480 seed 2 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. 1/3: the verb row wraps and "Leave" sits on a second line close to the key line. 1: the composer line ends in ".." (cut off). |
| 640x480 seed 2 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 640x480 seed 2 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. |
| 640x480 seed 2 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 960x540 seed 1 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. |
| 960x540 seed 1 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. |
| 960x540 seed 1 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. |
| 960x540 seed 1 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. |
| 960x540 seed 1 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. |
| 960x540 seed 1 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. |
| 960x540 seed 2 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 960x540 seed 2 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. |
| 960x540 seed 2 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. 1: the composer line ends in ".." (cut off). |
| 960x540 seed 2 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 960x540 seed 2 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. |
| 960x540 seed 2 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 1280x720 seed 1 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. |
| 1280x720 seed 1 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. |
| 1280x720 seed 1 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. |
| 1280x720 seed 1 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. |
| 1280x720 seed 1 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. |
| 1280x720 seed 1 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. |
| 1280x720 seed 2 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 1280x720 seed 2 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. |
| 1280x720 seed 2 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. |
| 1280x720 seed 2 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 1280x720 seed 2 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. |
| 1280x720 seed 2 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. |
| 1920x1080 seed 1 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 1 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 1 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 1 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 1 shop | 60.00% (see note) | 7: grey key line faint. 10: empty things area and empty chat above one line. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 1 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 2 street | 60.00% | 10: chat box ("Nothing yet.") and the area under the two things rows are large and empty. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 2 ring-offers | 60.00% | 7: the grey "Arrows move / E choose / Esc back" line in the offers window is faint on cream. 10: same empty chat and things areas. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 2 talk-reply | 60.00% | 7: grey key line under the verbs is faint. 10: chat box is empty above the three lines. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 2 board | 60.00% | 9: News (8) shows six rows and nothing says two more exist. 7: grey key line faint. 10: empty things area. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 2 shop | 60.00% | 7: grey key line faint. 10: empty things area and empty chat above one line. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |
| 1920x1080 seed 2 book-people | 60.00% | 10: People list takes a tall box for two or three rows. 6: red frame of the list and the red selected row look alike. 12 (opinion): small or blank white boxes over heads where the world draws a sign with no glyph. 7/10: drawn at 1:1, text is about 8 pixels high and the side is mostly empty. |

## Most serious

1. Board, News (8): six rows drawn, no mark of more (item 9), at every size.
2. Talk-reply at 640x480: the verb row wraps, and at 640 and 960 seed 2 the composer line is cut with an ellipsis (items 1 and 3).
3. Seed 2: blank white boxes over heads in board and book-people, and one all-black figure in a field (item 12, opinion). At 1920x1080 the frame is unscaled and the text is tiny.

Possible item 11 (not decided from a picture): the shop names its keeper ("kept by Malin", "kept by Hera") while the book lists strangers not yet named; check that the keeper is a person the character has met.

## Re-recording after LIVE

`check.ps1 -Target C:\BuildTemp\qaa-check -Out C:\BuildTemp\qaa-check-out` printed "all rows same": no picture was DIFFERENT, so nothing was copied and no other picture is a fault. The baseline talk pictures already carry the LIVE look (the patience sign, a moving town): the seed 1 talk-reply at 960x540 is byte-identical to the baseline file, and those files were written at 17:19 on 2026-12-14, after LIVE.
