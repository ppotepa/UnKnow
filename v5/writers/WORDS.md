# Task: the words people would use to describe each thing

The list file has one concept per line: `id<TAB>word<TAB>domain (kind)`. The world is a small medieval town
with some magic. For each concept, imagine ten very different people (a child, an old farmer, a scholar, a
foreigner with few words, a joker, a soldier ...) each describing it in one sentence WITHOUT naming it, for
someone who must guess it. Write down the telling words they would use.

Output: one line per concept, in list order: `id<TAB>word word word ...`

- 14 to 20 single lower-case words per line, separated by spaces, no commas. Most telling first.
- Use the plain word first and its common equals too (a cask: barrel keg vessel container round wooden hoops
  staves holds wine ale beer store roll cellar tap).
- Mix: what kind of thing it is (several names for the kind), what it looks like, what it does, what it is for,
  who uses it, where it is, what it is next to or the opposite of, how it feels.
- The base form is enough (bake, not baking/bakes/baked). Irregular forms are separate words: add them only if likely.
- Never the concept's own word or a form of it. Other concepts' words are fine.
- No empty words: the, a, and, of, some, thing, something, someone, very, can, make, use, have, get, do.
- Read the domain: `cook` as activity is the doing, as person is the worker; `sharp` as state is a way a thing is.
  The domain decides the sense (an `event` is something that happens, a `state` how someone or something is).
- Write from your own head. Do not open any other file than your list and this one; do not search the disk.
  Do not generate lines with a script from templates: each line is thought out. You may write the file in
  several parts and join them.

At the end check with a short command: the number of lines equals the list's, every id once, no line with fewer
than 12 words, no line that contains its own word. Report in at most 40 words.
