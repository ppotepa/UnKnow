# Where the kit came from

- The owner has no file `UnKnow_AUDIT_MASTER_v2_PL.md` on disk. Its only copy is the text the owner pasted into the coordinator's session on 2026-12-20.
- `pasted-message.txt` is that user message, taken verbatim from the session transcript. It includes the paste wrapper and the owner's line under it.
- `UnKnow_AUDIT_MASTER_v2_PL.as-pasted.md` is the pasted text without the wrapper.
- `UnKnow_AUDIT_MASTER_v2_PL.md` is the same text with one repair. In the blocks `anchors.tsv` and `bindings_review.tsv`, every run of four spaces is turned back into a tab, because the chat converted the tabs when pasting. Nothing else changed.
  - Before the repair: anchors.tsv 2318 bytes against 2168 declared; bindings_review.tsv 33744 against 27399.
  - After it: both match their declared size and sha256.
- `kit-extract.py` is the extractor from the document, unchanged. It ran as `python -I -B kit-extract.py UnKnow_AUDIT_MASTER_v2_PL.md` in a fresh directory and rebuilt all 10 files. Every declared size and sha256 matched. The files are in `kit/`.
- `kit.sha256` lists the hashes of the kit, of the three source texts and of the extractor.
