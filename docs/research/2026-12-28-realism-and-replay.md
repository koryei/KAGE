# What makes a driving game feel real and worth replaying

- **Date:** 2026-12-28
- **Verdict:** adapt. Judge realism by whether the world behaves consistently and answers the player, not by graphics alone.
- **Asked by:** the maintainer
- **Strength of evidence:** weak to moderate. This is a desk review of search excerpts, not of full papers, and no study found tests driving games directly.

## What the sources suggest

| Finding | What it means for KAGE | Source |
|---|---|---|
| Virtual worlds feel plausible when they behave consistently. This is not the same as looking realistic. | A lamp post that bends right matters as much as a better shader. Fix things that float, clip or ignore a hit. | [Skarbez and others](https://discovery.ucl.ac.uk/1550432/1/Slater_SkarbezTVCG.pdf) (virtual reality, not games on a screen) |
| In that work, a well-behaved body for the player mattered most. | The car, and the walking figure, deserve the most care. | [Summary](https://www.semanticscholar.org/paper/Plausibility-illusion-in-virtual-environments-Skarbez/bca896b4f64f55550676af2829be1a08aafc15ba) |
| Correct scale and no floating objects supported a "feeling of reality". | Check sizes of doors, cars, people and kerbs against each other. | [Replica room study](https://arxiv.org/html/1812.03441) |
| Sound format affected how real a game seemed. | KAGE is silent. Engine, tyre and crash sound are a large gap. | [Image versus Sound](https://www.researchgate.net/publication/220168902_Image_versus_Sound_A_Comparison_of_Formal_Feature_Effects_on_Presence_and_Video_Game_Enjoyment) |
| People keep playing when they feel skilled, free to choose, and connected to others. | Show the player they are getting better, and give them more than one thing to try. | [Ryan, Rigby and Przybylski, 2006](https://selfdeterminationtheory.org/SDT/documents/2006_RyanRigbyPrzybylski_MandE.pdf) (not read in full; recalled from general knowledge) |
| Burnout rewards risk, such as near misses and wrong-way driving. | Reward the daring driving the player already does. | [Film Stories](https://filmstories.co.uk/features/burning-rubber-the-race-to-recreate-burnout/) |

## What to do, in order

1. **Now (Phase 1):** walking, the jet, and consistency fixes. The person at Gate G1 notes anything that "felt fake".
2. **First in Phase 2:** sound.
3. **Then one replay loop:** a timed route with a saved best time and an instant restart, plus points for near misses and drifts.
4. **Later:** reasons to choose, such as a second car that handles differently and several routes.

Sound and the replay loop wait because `CLAUDE.md` holds Phase 2 until Gate G1 passes.

## How we could prove this wrong

Give a few people the build. Count how many restart a timed route without being asked, and how long they play.
Decide before testing: if fewer than half restart it three times, the loop is not working and needs a different idea.

## Proposed principles (not adopted until the maintainer approves)

1. When looks and consistent behaviour compete, fix behaviour first.
2. When realism and clear control compete, keep the car readable and responsive.
3. When a new feature and the weakness of an existing one compete before Gate G1, fix the weakness.

## Proposed goals (not adopted until the maintainer approves)

| Goal | Measure | Today | Target | Must not get worse |
|---|---|---|---|---|
| Pass Gate G1 | Scorecard in `PLAN.md` section 8 | Not scored by a person | Each item 3 or more, average 3.5 | 60 frames per second on the Mac |
| Smooth play | 95th percentile frame time on the Mac | Not measured | 16.7 ms or less | Visual scores |
| Worth replaying (Phase 2) | Players who restart a route three times unprompted | No route exists | Half or more | Handling score |
