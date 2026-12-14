# Music · research: sampling, sources, and what to look for

**A study, 2026-12-14.** The owner heard the first build of the [music graph](music-implementation.md). The verdict: "not bad overall". Three asks came with it. Research sampling. Find the kind of music we want, with open sources such as Wikimedia Commons. Study fairy-tale, catchy and allegro material. The owner also reported that the music "sometimes sounds like farting". Section 1 explains that sound, because it is the cheapest win.

**What this study is.** It is desk research from web searches, plus a reading of our own theme data. Nothing was built, and nobody listened to an A/B comparison. Where a statement comes from general knowledge and not from a source found here, it says so.

**A rule this touches.** Decision 24 says the project "takes nothing from outside: pixels, font, tiles, sound and words are made by its own code". Two of the three sampling routes in §2 take something from outside: a recording, or a public-domain melody. Only the owner can change that. Every route below says which side of the rule it is on.

## 1. Why it sometimes sounds like farting

This comes from reading the eight theme files and the synthesizer. No A/B listening test confirmed it, but the causes are concrete, and each can be fixed in a few lines.

| # | Cause | Where | Why it sounds that way | Fix |
|---|---|---|---|---|
| F1 | **Noise drums at low pitch.** Our noise voice clocks its shift register once per cycle of the note's pitch. A noise "note" at MIDI 40–62 clocks at only 82–294 Hz. | `DRUMS`/`TICK`/`TAMB` in day (48), fear (40), tension (40), hearth (50), tavern (62) | A slowly clocked random square wave is a low, rasping burst. It sounds like a raspberry, not a hi-hat. On the NES the noise clock runs from about 4.7 kHz up to hundreds of kHz ([nesdev: APU Noise](https://nesdev.org/wiki/APU_Noise)). The worker packet told the composers to use "N(36..48)" for hats. That was the coordinator's error. | Hats and shakers at MIDI 115–127, a snare at 100–110 with a decay under 50 ms. Make kicks on the triangle with a fast downward pitch drop, not with noise. Add the short (93-step, metallic) noise mode as an option. |
| F2 | **Narrow pulse with a downward slide.** | fear `LEAD` (12.5 % duty, `Slide(18, 12)`) | A thin, nasal pulse that drops in pitch is the classic "pfff". | Use 50 % or 25 % duty below about MIDI 72, and no downward slides on narrow pulses. Keep slides for upward "whoosh" figures. |
| F3 | **Pulse chords in the low register.** | hearth `CHORD` arpeggios at MIDI 47–50 | A low square arpeggio cycles fast and sounds gurgling and buzzy. | Keep pulse voices at MIDI 55 or above. The bass belongs to the triangle. |
| F4 | **Aliasing.** Our square is naive (it jumps from one sample to the next) at 22,050 Hz. | every pulse voice, worst above MIDI 84 | Harmonics above 11 kHz fold back as tones that are not in tune with the note: a dirty, "farty" edge. | A PolyBLEP correction at each edge ([Kleimola et al. 2010](https://mural.maynoothuniversity.ie/4100/1/SMC2010.pdf), [Stanford CCRMA](https://ccrma.stanford.edu/~juhan/vas.html)). It can be done in integers. Simpler: render at 44,100 Hz and halve, and put a gentle one-pole low-pass on the mix. |
| F5 | **Triangle bass too low.** | fear, tension (MIDI 28), day (31) | 41–49 Hz is below what laptop speakers play, so only the edges of each note come through, as thumps. | Keep the bass at MIDI 36–40 or above, or double it an octave up at a low volume. |
| F6 | **Attacks of 5–10 samples on pulses.** | fear `HIT`, `STAB`, tension `HIT` | A step that fast is a click at every note. | An attack of at least 40 samples, about 2 ms. |

**Recommended first step:** fix F1, F2 and F3 in the theme data. That is about 20 lines and needs no new code. Then render `walk.wav` again and compare. F4 is a synthesizer packet.

## 2. Sampling: three routes

"Sampling" can mean three different things here. They differ in cost, in sound, and in how they sit with decision 24.

### 2a. Samples made by our own code (keeps decision 24)

These are classic chip and tracker techniques that give richer timbres with no outside data.

- **Wavetables.** Draw one cycle of a wave as 32 levels of 4 bits, as the Game Boy's wave channel does. Trackers let a composer draw them by hand ([Furnace: Game Boy](https://tildearrow.org/furnace/doc/v0.6/4-instrument/game-boy.html), [hUGETracker](https://superdisk.github.io/hUGETracker/print.html)). One table is 16 bytes. Organ, flute, "string" and soft bass shapes are each a table.
- **Karplus–Strong plucked string.** A delay line with an averaging filter. It plays harp, lute and music-box plucks, all in integers. This is the fairy-tale "harp" for almost nothing (general knowledge).
- **Two-operator FM.** Bells, celesta and glockenspiel: the "sugar-plum" timbre (general knowledge).
- **Noise shaped into drums** (see F1), and a triangle kick with a pitch drop.

**Cost:** a few hundred lines in `synth`, and almost no data. **Sound:** still chiptune, but warmer and more "storybook". **Recommended as the main route.**

### 2b. Recorded samples from open sources (needs decision 24 changed)

This is the tracker (MOD) way: short recordings of single notes, pitched by playback speed.

- **Where.** Wikimedia Commons has instrument categories such as [Sounds of musical instruments](https://c.enwp.org/wiki/Category:Sounds_of_musical_instruments) and [Sounds of violins](https://commons.wikipedia.com/wiki/Category:Sounds_of_violins). The violin category asks for scales and single notes, which is exactly what is needed. Commons accepts only free licences ([Commons: Free media resources/Sound](https://commons.wikipedia.com/wiki/Commons:Free_media_resources/Sound)), but each file's own licence must still be checked. The University of Iowa's [Musical Instrument Samples](https://theremin.music.uiowa.edu/MIS.html) are single notes recorded in an anechoic room. Reports say they are free to use "without restriction" ([mirror of the terms](https://datahub.prod.datopian.com/dataset/mis-uiowa), [rekkerd](https://rekkerd.org/musical-instrument-samples-from-the-university-of-iowa-electronic-music-studios/)), but nothing explicit about commercial use was found. Freesound has CC0 files ([Commons list of sound resources](https://commons.wikipedia.com/wiki/Commons:Free_media_resources/Sound)).
- **Licence rule.** Take only public domain or CC0. CC BY needs an attribution screen. CC BY-SA could pull share-alike terms onto the game, so avoid it.
- **Size.** One note as 8-bit, 11,025 Hz mono, about 0.3 s with a loop, is about 3 KB. Sixteen instruments come to about 50 KB: possible within decision 38.
- **Pipeline.** An offline script under `scripts/` that trims, normalises and finds loop points. It writes Rust byte arrays and a licence table, `docs/music-sources.csv`, with the URL, licence and a hash of each file.

**Cost:** a sampler voice in `synth` and the script. **Sound:** moves away from chiptune towards a tracker or "16-bit" sound.

### 2c. Public-domain melodies as material (needs decision 24 changed, or used only as models)

Take the melodies, not the recordings, and write them in our own score format.

- **Composition and recording are separate rights.** A recording has its own term ([IMSLP: Copyright Made Simple](https://imslp.org/wiki/IMSLP:Copyright_Made_Simple)). So does a modern arrangement or transcription of an old tune ([Musica on arrangements](https://musicanet.org/robokopp/copyrigh.html)). The safe path is to transcribe from an old printed original ourselves, or to use a file whose licence is public domain or CC0.
- **Sources of notes.**
  - [IMSLP](https://imslp.org/) has scans of originals, for example [Playford, *The Dancing Master* (1651)](https://imslp.org/wiki/The_Dancing_Master_(Playford,_John)), full of modal dance tunes, including a Phrygian one ([Ceolas notes](https://www.ceolas.org/pub/tunes/abc.tunes/Playford.txt)), and [Kolberg, *Pieśni ludowe*](https://imslp.org/wiki/Pieśni_ludowe_do_śpiewu_(Kolberg,_Oskar)). Kolberg's complete works are also on Polona ([Kolberg catalogue](https://nimit.pl/wp-content/uploads/files/kolberg_katalog_utworow.pdf)).
  - The [Mutopia Project](https://www.mutopiaproject.org/) has LilyPond sources that a machine can read, but the licence varies piece by piece: some public domain, many CC BY or CC BY-SA ([licence details](https://ibiblio.org/mutopia/legal.html)).
  - Commons holds [MIDI files of classical music](https://commons.wikimedia.org/wiki/Category:MIDI_files_of_classical_music) and the categories [Traditional music](https://commons.wikimedia.org/wiki/Category:Traditional_music) and [Folk songs](https://commons.wikimedia.org/wiki/Category:Folk_songs). Licences are per file.
  - [Musopen](https://musopen.org:443/faq/) cannot guarantee that what its users upload is public domain.
  - The ABC [Nottingham Music Database](https://abc.sourceforge.net/NMD/) has more than 1,000 folk tunes, but no clear licence was found.
- **Pipeline.** An offline converter from ABC, LilyPond or MIDI to our `Cell` rows. A person picks the motif cells and writes our own variations. A whole famous tune is never pasted in.
- **Not yet free everywhere.**
  - Prokofiev's *Peter and the Wolf* is public domain in the EU since 2024, but probably not in the US until about 2031 ([IMSLP](https://imslp.org/wiki/Peter_and_the_Wolf,_Op.67_(Prokofiev,_Sergey)), [RISM 2024](https://rism.info/in_the_news/2024/01/25/musical-public-domain-2024.html)).
  - From general knowledge: Sibelius (died 1957) is not free in the EU until 2028. For anyone who died after about 1930, check both the EU and the US.

## 3. What music we are looking for

**Fairy-tale colour** (general knowledge, partly confirmed by how stock libraries tag such music: [Musicfox "fairy tale"](https://www.musicfox.com/en/theme/fairy-tale/1)):
- the Lydian raised fourth for wonder;
- whole-tone runs for magic and the uncanny;
- celesta, glockenspiel and music-box timbres (FM or wavetable in our synth);
- harp arpeggios (Karplus–Strong);
- dance rhythms from folk music: jig, mazurka, polka, krakowiak.

**Catchy, a working checklist** (general knowledge of melody writing; use it when reviewing a theme):
1. A motif of 3 to 5 notes, said twice with a small change, then answered. This is the "sentence": 2 + 2 + 4 bars.
2. Mostly stepwise motion, with one characteristic leap. The range stays within about an octave and a fourth.
3. A rhythmic hook, such as a dotted figure or a syncopation, that comes back.
4. A clear cadence at the end of the loop, so that 8 or 16 bars repeat without fatigue.
5. Bass and melody in contrary motion, and a chord change at least every bar.

**Tempo words → our BPM** (approximate; marks vary by period):

| Mark | BPM | Our themes |
|---|---|---|
| Adagio / Lento | 56–76 | Night |
| Andante | 76–108 | Stranger, Hearth (title) |
| Allegretto | 100–128 | Day, Friend |
| Allegro | 120–168 | Tavern, Tension at high intensity |
| Presto | 168–200 | Fear at intensity 3 |

## 4. Candidate public-domain models, by theme

These are models to study for rhythm, mode, form and orchestration. They are not tunes to paste in. Quoting a very famous theme makes the game sound borrowed, so the folk tunes are the safer quotes. All composers listed died before 1936 unless noted. Check each source's own licence before transcribing.

| Theme | Models | What to take |
|---|---|---|
| Day | Playford dance tunes (1651); a Polish krakowiak (Kolberg); Haydn and Mozart allegretti | a bright 2/4 walking hook and a dotted rhythm |
| Night | *Scarborough Fair* (trad., Dorian); Satie, *Gymnopédie No. 1* (1888); Grieg, *Solveig's Song* | a slow Dorian line and open fifths |
| Tavern | Irish jigs (*The Irish Washerwoman*, trad.); Polish oberek and mazurka (Kolberg); Brahms, *Hungarian Dance No. 5* | the 6/8 drive, accents on the 3rd beat, accelerando |
| Tension | Grieg, *In the Hall of the Mountain King* (1876); Mussorgsky, *Gnomus* (1874) | **the model for our intensity layers**: one ostinato that gets louder, faster and more crowded |
| Fear | Rimsky-Korsakov, *Flight of the Bumblebee* (1900); Saint-Saëns, *Danse macabre* (1874); Dukas, *L'apprenti sorcier* (1897; Dukas died 1935, so public domain in the EU since 2006) | chromatic perpetual motion, the tritone, presto ostinato |
| Friend | Humperdinck, *Abendsegen* (*Hänsel und Gretel*, 1893); Tchaikovsky, *Dance of the Sugar Plum Fairy* (1892); Brahms, *Wiegenlied* | the warm Lydian colour of a music box or celesta |
| Stranger | Mussorgsky, *Il vecchio castello*; Grieg, *Anitra's Dance*; *Greensleeves* (trad.) | an Aeolian or Phrygian line that ends open |
| Hearth | Grieg, *Morning Mood*; Moniuszko, mazur from *Straszny dwór* (1865); Mussorgsky, *The Great Gate of Kiev* | a broad, singable home motif that can be quoted in other themes |

## 5. Recommendation

1. **Now, no decision needed:** fix F1, F2, F3, F5 and F6 in the theme data, and render the WAVs again.
2. **Next packet:** a PolyBLEP square (F4), wavetables, a Karplus–Strong pluck and an FM bell in `synth` (route 2a). This gives the fairy-tale timbres while the game still takes nothing from outside.
3. **The owner decides** whether to relax decision 24 for:
   - (b) short public-domain or CC0 instrument samples, with a licence table;
   - (c) public-domain melodies as motif material, transcribed by us from old originals.

   If yes to (c), start with Playford and Kolberg. They are folk, not famous, catchy, and in old modes that fit our themes.
4. **Rewrite the themes against the "catchy" checklist of §3,** with one model from §4 for each, studied and not copied.

## Sources

- [nesdev: APU Noise](https://nesdev.org/wiki/APU_Noise) · [APU basics](https://www.nesdev.org/wiki/APU_basics)
- [Kleimola et al., SMC 2010 (PolyBLEP)](https://mural.maynoothuniversity.ie/4100/1/SMC2010.pdf) · [Stanford CCRMA: virtual analog oscillators](https://ccrma.stanford.edu/~juhan/vas.html)
- [Furnace: Game Boy instrument](https://tildearrow.org/furnace/doc/v0.6/4-instrument/game-boy.html) · [hUGETracker manual](https://superdisk.github.io/hUGETracker/print.html)
- [Commons: Sounds of musical instruments](https://c.enwp.org/wiki/Category:Sounds_of_musical_instruments) · [Commons: Free media resources/Sound](https://commons.wikipedia.com/wiki/Commons:Free_media_resources/Sound) · [Commons: MIDI files of classical music](https://commons.wikimedia.org/wiki/Category:MIDI_files_of_classical_music) · [Commons: Traditional music](https://commons.wikimedia.org/wiki/Category:Traditional_music) · [Commons: Folk songs](https://commons.wikimedia.org/wiki/Category:Folk_songs)
- [University of Iowa MIS](https://theremin.music.uiowa.edu/MIS.html) · [terms as mirrored](https://datahub.prod.datopian.com/dataset/mis-uiowa)
- [Mutopia Project](https://www.mutopiaproject.org/) · [Mutopia licences](https://ibiblio.org/mutopia/legal.html) · [Musopen FAQ](https://musopen.org:443/faq/)
- [IMSLP: Copyright Made Simple](https://imslp.org/wiki/IMSLP:Copyright_Made_Simple) · [IMSLP: Peter and the Wolf](https://imslp.org/wiki/Peter_and_the_Wolf,_Op.67_(Prokofiev,_Sergey)) · [RISM: musical public domain 2024](https://rism.info/in_the_news/2024/01/25/musical-public-domain-2024.html)
- [IMSLP: Playford, The Dancing Master](https://imslp.org/wiki/The_Dancing_Master_(Playford,_John)) · [Ceolas Playford ABC](https://www.ceolas.org/pub/tunes/abc.tunes/Playford.txt) · [IMSLP: Kolberg, Pieśni ludowe](https://imslp.org/wiki/Pieśni_ludowe_do_śpiewu_(Kolberg,_Oskar)) · [Kolberg catalogue (Polona, oskarkolberg.pl)](https://nimit.pl/wp-content/uploads/files/kolberg_katalog_utworow.pdf)
- [ABC Nottingham Music Database](https://abc.sourceforge.net/NMD/) · [Musica on arrangements](https://musicanet.org/robokopp/copyrigh.html) · [Musicfox "fairy tale"](https://www.musicfox.com/en/theme/fairy-tale/1)

See also [the music knowledge](music-knowledge.md): chiptune craft, percussion recipes and a signature sound.
