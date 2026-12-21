# G7 diagnosis (coordinator, 2026-12-20)

Y2's "a told shortage does not reach the leader" was measured with a test that could not show it:
1. The line "There is no bread (in the town)." is not read at all ("Sorry, what do you mean?"); "We have no bread.", "The town has no bread.", "The tavern has no bread.", "Nobody has bread." and "I have no bread." are read. "We are out of bread." and "There is no grain." are not. (chat lab, seed 1, Wina Drayley.)
2. In the headless script path the line goes to whoever is present: at 06:30 nobody (seed 1 and 2); at 12:00 nobody on seed 1, three people on seed 2, and the leader (holder 0) is not among them.
3. `told_shortage` reads only what the leader itself holds (`soc.minds.held_of(leader)`), told, at least 50 percent sure, at most 3 days old. The unit tests that read "I have no bread." into the leader's mind pass; so the edge works when the leader holds the claim.
Open: no mechanism carries a claim from a resident to the leader except gossip; its rate on a 6 to 10 day run is not measured. Chronicle diffs test vs control: 0 lines in every headless run (4 runs, seeds 1, 2).
Next: (a) the existential "There is no X" and "out of X" are unread (lingua gap, new defect); (b) measure with the leader as the listener (needs the leader's name; no chat lab view of the leader); (c) decide whether a told shortage must travel (design).
