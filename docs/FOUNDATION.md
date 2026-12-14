# Project foundations

UnKnown is a seeded social RPG prototype. The town continues to act while the player travels, works or sleeps. Residents hold individual beliefs, make commitments and react to evidence with the information available to them.

The simulation owns outcomes and knowledge. Rendering, input, sound and the optional presentation layer sit outside its deterministic core. The current playable build uses an offline rule policy and structured English dialogue. Learned policy and language-model experiments are research directions.

## Decisions

- The game runs without online services or credentials.
- Identical seeds and inputs should produce identical simulation outcomes. Run records support strict replay.
- The playable demo takes place inside one settlement and ends after the final dinner and morning. Participation in jobs, rumours and group conversations is optional.
- A group turn has one speaker and one direct addressee. Other people can hear public speech according to reach. Each resident retains the evidence they actually received.
- The small executable is a design constraint. The 500,000-byte target is provisional and development builds may exceed it.

## Further reading

- [Demo design](demo-one-more-bowl.md)
- [Implementation map](demo-implementation.md)
- [Group conversations](group-conversations.md)
- [Running the game and verification](demo-play.md)
