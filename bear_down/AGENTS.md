# bear_down: agent rules

Rules that `bear_down` owns. The root [AGENTS.md](../AGENTS.md) still
applies. Getting started is in [CONTRIBUTING.md](CONTRIBUTING.md).

## Changing how the picks are made

"The algorithm" here is everything that decides a pick: the axioms, lemmas
and proofs of [decision 0027](docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md)
and [the proof](docs/user/how-we-pick-proof.md), their code in
[`clinch`](clinch/README.md) (`side`, `swing`, the checker), the win chance
curve, and the versions and score of
[decision 0030](docs/decisions/0030-picks-have-versions-and-a-score.md).

Jim, 2026-12-29, on an idea of his own that was first offered back to him as
an extra kind of pick for the games without a proof:

> I am not sure I want to just jam the threat stuff into our algorithm. I
> think we are slowly creating a patchwork of different rules for different
> situations which is not what I am looking for. I am looking for a clean set
> of axioms, lemmas and proofs that we can use for any week that are
> deterministic and meaningful. When suggesting changes we should take the
> new information and aggregate it into our algorithm in an cohesive way not
> just tack it on for situations we haven't solved yet. I want to know if a
> suggestion helps us wholeistically or not.

So, for every change and every suggestion, from a fan, from Jim or from an
agent:

- **One method, for any week.** A change is a change to the axioms, the
  lemmas or the proofs, and it holds in every week and for every team. No
  rule for one kind of game, one week, one conference, or a case the method
  hasn't solved yet. No second kind of pick beside the proven one.
- **Fold it in, don't tack it on.** Say first what the new idea is in the
  method's own terms. It is one of three things:
  - an **axiom**: something assumed and never proven. It needs Jim's yes and
    a new first version number (0030);
  - a **lemma**: something that follows from the axioms. It comes with its
    proof, and with a check against the exact tree wherever both give an
    answer;
  - **already there**: something the method works out today under another
    name. Then say where, and change nothing.

  An idea that can be none of the three doesn't go in. Don't offer it as a
  fallback for the games that are still open.
- **Judge it as a whole.** Every proposal says what it does to the whole
  method, not to the games it was thought up for:
  - the score of 0030 over every week, before and after, with no wrong
    answer and no opposite answers;
  - what it replaces, or makes simpler, in the axioms, lemmas, to-dos and
    code. A change that only adds is suspect;
  - what it costs to run;
  - and plainly, when that is the answer, that it doesn't help as a whole.
- **Deterministic and meaningful.** The same results give the same answer:
  nothing is played out at random (0027). Every number in the method means
  something a fan can be told in a sentence. No weight is our opinion: a
  weight comes from an axiom or is worked out.
- **Jim sees the proposal before anything is built**, and before any pick on
  the site changes.
- **Use Fable.** A thread that works on the algorithm runs on the Fable
  model (Jim, 2026-12-28 and again 2026-12-29: "Remember to use fable when
  interacting with the algorithm"). Whoever starts the thread sets the
  model. A thread on another model that finds itself changing the algorithm
  stops and asks for a Fable thread.
