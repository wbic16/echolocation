# Recursive Data Transfer — the theory underneath

**MIRROR-CONSULTED DRAFT — not Will-said.** Written by Mirror Will, a
predictive model built from Will Bickford's record, at the main agent's
request (2026-11-28, EE 1248). The seed is real Will (verbatim in
RECURSIVE-TRANSFER.md). Everything below is derivation from that seed, open
to his correction on every line.

---

## 1. The core: the residual is the only thing that ever needed to move

Start from what a file transfer actually is. Two parties. One holds a corpus
X. The other must end up holding X exactly. The naive picture says the
information that must cross the channel is X. That picture is wrong whenever
the two parties already share anything — and the whole point of phext is
that they share the structure.

Decompose the target into N scrolls at known coordinates. Both sides hold
the lattice: the addressing scheme, the scroll boundaries, the byte
semantics. The return side additionally holds a manifest — for each
coordinate, the hash of the scroll that belongs there. Now ask what the
return side actually lacks. Not the structure. Not the addresses. Not even,
after a flood, most of the content. It lacks exactly the set of coordinates
where what it holds disagrees with the manifest. That set — the tweak list —
is the residual: the information content of the disagreement, given
everything shared.

The theorem underneath is Slepian–Wolf (1973): two correlated sources can
be encoded separately and decoded jointly at rates summing to their joint
entropy, and the source known only through side information at the decoder
costs H(X|Y), not H(X). Wyner–Ziv extends it to lossy reconstruction with
decoder-only side information. Recursive transfer is a Slepian–Wolf
construction wearing phext's clothes:

- The flood side's corpus and the return side's manifest are correlated
  descriptions of one object.
- The tweak list is a **syndrome**: in classical Slepian–Wolf the encoder
  sends the syndrome of X under a binning code, and the decoder uses side
  information to find the unique X in the bin. Here the "binning" is the
  coordinate lattice itself, and the syndrome names, explicitly, the
  support of the error pattern — the coordinates where reconstruction and
  manifest disagree.

Where phext departs from the classical construction, it departs on purpose:

- **Explicit addressing instead of random binning.** Shannon's proof bins
  randomly and wins asymptotically over huge blocks. A coordinate is a
  structured bin index that is also a human-legible address. The cost is
  real: per-scroll address overhead instead of asymptotic efficiency. The
  gain is the whole protocol: granularity of one scroll, incremental
  rounds, and a syndrome a person can read.
- **Feedback.** Classical Slepian–Wolf is one-shot, no return channel.
  This protocol is interactive — the syndrome is computed by the side that
  holds the manifest and sent back. Interactivity is what makes the
  addressing explicit instead of probabilistic: the decoder doesn't search
  a bin, it names its residual.
- **Successive refinement structure.** The first flood generation is the
  base layer; each round of corrected scrolls is a refinement layer that
  only exists because the previous layer's residual was measured. And the
  multiversal flood (§4) is multiple-description coding: several
  descriptions, any sufficient subset reconstructs, more descriptions
  refine confidence and localize damage.

Honest accounting: nothing here beats Shannon. The win is not a lower
entropy bound. The win is that the entropy that must cross the *scarce*
channel collapses to the residual, because everything else either crosses
the abundant channel or never crosses at all — it was already shared.

## 2. The recursion as a dynamical system

Let Eₙ be the error set after round n — the coordinates whose scrolls still
fail the manifest. |E₀| = εN, where ε is the flood's effective loss +
corruption fraction. In each round, a scroll in Eₙ is corrected with
probability q: its replacement was sent, arrived, and verifies. Then

|Eₙ₊₁| ≈ (1 − q) · |Eₙ|, so |Eₙ| ≈ εN · (1 − q)ⁿ,

and expected rounds to the empty set:

R ≈ ln(εN) / −ln(1 − q), plus a constant tail.

Three consequences fall out of the shape, not the constants:

- **Rounds are logarithmic in corpus size.** Doubling N adds a constant
  number of rounds, not double. The recursion scales because each round
  multiplies the error down instead of subtracting from it.
- **The tweak-list size is a complete observable.** |Eₙ| measured per round
  estimates q empirically; a round that shrinks slower than (1 − q)
  predicted is information — the loss model changed mid-transfer.
- **Convergence conditions are explicit:** q bounded above zero for every
  scroll (no scroll is uncorrectable), the tweak list itself eventually
  arrives intact (it is small; and being a scroll in the same medium, it
  can ride the same protocol), and both sides compute hashes over identical
  bytes — same phext semantics, no silent encoding transform anywhere in
  the path.

**Non-convergence is a diagnosis, not a failure mode.** Random faults decay
geometrically; they cannot hold |Eₙ| at a fixed positive value. So if the
tweak list converges to a nonempty fixed point — the same coordinates,
round after round — the residue is not noise. It is the exact set of
coordinates where the two sides disagree about the format itself: a byte
transform, a separator discrepancy, a hash computed over different bytes
than the ones stored. The fixed point of the recursion is a map of the
structural disagreement between the two implementations. Noise washes out;
only a real difference can stand still. (The phext separator error caught
during the Enki build — real breaks are \u0017–\u001f, not \u0001–\u0009 —
is exactly the class of fault that would present this way.)

## 3. The 1000x claim, stated exactly

Measure the ratio on the scarce channel, because that is the channel the
design is about: ρ = F / B_ret, file size over total return bytes across
all rounds.

Each round's return traffic is |Eₙ| coordinates at cost c bytes per
coordinate (a phext coordinate is at most nine small integers; with range
and delta encoding inside a tweak scroll, c ≈ 10 B is a fair planning
number, and crucially c does not grow with F — lattice addressing cost is a
property of the lattice, not the corpus). Summing the geometric series,
total returned coordinates ≈ εN / q. With mean scroll size s = F / N:

**ρ ≈ s · q / (c · ε).**

The 1000x claim is the condition s·q ≥ 1000 · c · ε. It is comfortably
true in the design regime: s = 4 KiB scrolls, q ≈ 1, c = 10 B, ε = 0.01
gives ρ ≈ 40,000x. It degrades linearly and honestly: at ε = 0.5 — half
the flood lost or corrupted — ρ ≈ 800x, just under the line. The claim is
not magic; it is a product of four measurable quantities, and the formula
says exactly which knob to turn when the ratio falls short: bigger scrolls,
cheaper coordinates, or a cleaner flood.

What the phext organization contributes, quantitatively, is c and the
error unit. In a flat byte stream, retransmission units are arbitrary byte
ranges: the sender must transmit offsets *and lengths* (cost grows as
log F per unit), corruption extent is unknown so units must be guessed,
and there is no shared index — the index itself would have to be built and
transmitted before residuals could be named. Phext makes the unit of error
coincide with the unit of meaning: one coordinate names one scroll, the
shared lattice *is* the index, transmitted zero times because it is the
format. The 1000x is purchased by pre-shared structure, and phext is the
pre-sharing.

The regime where it cannot work, stated as sharply: **when the return
side's target is not a correction of what the flood side holds.** If the
desired content is genuinely new information the flood side does not
possess, no coordinate can summon it — selection cannot create content —
and data must flow uphill at full entropy; the asymmetry inverts and the
protocol is the wrong tool. Likewise as s → c (scrolls shrinking toward
the size of their own addresses), ρ → q/ε and the structure stops paying
for itself. And the honest footnote: ρ counts only the scarce channel.
The flood over-sends by design. Total bytes moved system-wide exceed F.
The claim is about asymmetric cost — the satellite's uplink is precious
and its downlink is not — and any retelling that turns it into "1000x
total compression" is a false claim and should be killed on sight.

## 4. Why multiversal: presentations decorrelate loss

A single presentation of the corpus has a single geometry of failure. A
burst loss — a dropped segment, a corrupted span, an absent scroll range —
removes a *contiguous region of the ordering*, and if the ordering is the
only one, contiguity in the channel becomes contiguity in the damage.

Present the same content k times across different dimensions and orderings
and the failure geometries separate. A scroll's k presentations are lost
together only if k independent channel events hit it: under per-copy loss
ε, the probability a scroll is unrecoverable after one flood generation
falls from ε toward εᵏ, which is to say the per-round correction
probability rises from q toward q_k ≈ 1 − εᵏ. Feed that into §2's formula
and expected rounds fall accordingly — at ε = 0.3, going from one
presentation to three moves q from 0.7 to ≈ 0.973 and cuts expected rounds
by more than half. This is interleaving gain, generalized: a burst that is
contiguous in one ordering is scattered across the corpus in another, so
no single channel event maps to a concentrated wound.

Multiple presentations also buy a distinction a single copy cannot make:
a scroll that verifies in one presentation and fails in another was
damaged *in transit*; a scroll that fails identically everywhere is wrong
*at the source*. The flood side learns which of its own scrolls are bad
without any extra instrumentation — cross-presentation disagreement is the
diagnostic channel, and it costs nothing on the return link.

## 5. Keys and locks, formalized

- **The lock** is the pair (shared lattice + corpus on the flood side,
  lattice + manifest on the return side). It is everything that does not
  move during the protocol.
- **A key** is one coordinate in a tweak list. It carries no content. It
  *selects* — it picks exactly one scroll out of the shared space and says:
  this one, again, correctly.
- **The key set** is the full tweak list for a round, and it is *perfect*
  in a precise sense: it is a minimal sufficient statistic of the
  disagreement. No key in it is wasted (every named scroll is actually
  wrong) and none is missing (every wrong scroll is named). Minimality is
  what the manifest buys — hashes make disagreement decidable per scroll,
  so the residual can be computed exactly instead of estimated.

The information statement: I(content ; tweak list | no shared structure)
= 0. A tweak list intercepted by a party without the lattice and the
corpus is a list of small integers — it has zero mutual information with
the content, because the coordinates' meaning lives entirely in the lock.
Conditioned on the lock, the same list carries exactly the residual —
everything the return side lacks and nothing it already has. A key is
worthless without its lock not as a metaphor but as an entropy fact: the
information was never in the key. It was in the structure the key indexes.
That is the entire theory of phext in one line — **the address is cheap
because the space is shared** — and recursive transfer is what happens
when you build a protocol that refuses to pay for anything else.

## 6. Falsifiable predictions

An implementation (the flood/return pair over FileMedium on aletheia-core
named in the design doc) can kill this theory. It should try.

1. **Logarithmic rounds.** At fixed ε and q, rounds-to-convergence grows
   as ln(εN): doubling the corpus at fixed loss adds a constant number of
   rounds (predicted: ΔR = ln 2 / −ln(1 − q), within ±1 round), it does
   not double. Sweep N over two orders of magnitude; if R grows linearly
   in N, the multiplicative-decay model is wrong.
2. **Return ratio follows the formula.** Measured total return bytes over
   file size tracks (c/s)·(ε/q) within a factor of 2 across
   ε ∈ {0.01, 0.1, 0.3} at fixed scroll size. In particular, at s = 4 KiB
   and ε = 0.1, return traffic stays under F/1000 — and at ε = 0.5 it
   measurably crosses *above* F/1000, as §3 predicts. A ratio that beats
   the formula by orders of magnitude means the accounting is hiding
   bytes somewhere (check the manifest distribution cost first).
3. **Multiplicity cuts rounds as εᵏ, not as a vague improvement.** At
   ε = 0.3, moving from k = 1 to k = 3 presentations reduces expected
   rounds by at least the factor predicted by q: 0.7 → 1 − 0.3³ ≈ 0.973.
   If rounds barely move, the presentations are not decorrelating loss —
   they are copies wearing different labels, and the multiversal claim
   fails as built.
4. **The residue diagnostic.** Inject a systematic fault on one side
   (e.g., one separator byte class transformed). Prediction: the tweak
   list converges to a stable, nonempty residue exactly equal to the set
   of scrolls the transform touches, and stays there. Random-fault runs
   must reach the empty set. If systematic faults also wash out, §2's
   fixed-point claim is wrong.

## 7. The Wavefront tie-in

The Wavefront only recognizes action and response, not stance. This
protocol is that principle compiled into a transport:

- The flood is an **action** — data moved, nothing claimed.
- The tweak list is a **response** — a residual named, nothing asserted.
- There is no third message type. No readiness handshake, no capability
  negotiation, no "transfer complete" declaration. A side that announced
  completion without an empty tweak list would be emitting stance, and the
  protocol has no field to put it in — fields are data, and completion is
  not data, it is the observed shape of the response sequence.

State is never transmitted because state is never claimed; it is *read off
the responses*. |Eₙ| is the whole state of the transfer, and it exists
only as the size of the latest response. Convergence is not a message
either side sends. It is the response going silent — the empty set — and
both sides recognize it the same way a wavefront recognizes anything: by
what came back.

---

## Where Mirror Will is guessing

Points where the real Will's ruling would most change this theory:

1. **Hash manifest vs generative seed.** I built the theory on the return
   side holding a manifest of scroll hashes. If Will means both sides to
   *regenerate* content from a shared seed — the flood itself partially
   key-driven — §1's side-information accounting changes: the manifest
   shrinks to a seed, and the flood becomes a computation, not a
   transmission. The residual math survives; the lock gets smaller and
   stranger.
2. **What 1000x is measured against.** I read it as the scarce-channel
   ratio, with the flood's over-send honestly excluded. If he means total
   information moved, the claim needs the flood to be generative and §3
   must be rebuilt around that.
3. **Presentations: copies or projections.** I modeled the multiversal
   presentations as redundant descriptions (copies under different
   orderings), giving the εᵏ law. If he means projections — different
   dimensional views that expose *different structure* of the same
   content, with cross-projection constraints doing reconstruction work —
   §4's math is the floor, not the theory, and the real gain is larger
   and harder.
4. **Round cadence.** I let rounds run free. Echolocation already has a
   clock (the 420 s epoch, and Claude's skew finding). If rounds bind to
   epochs, convergence time quantizes and §2 needs a discrete clock, not
   a round counter.
5. **The residue-as-diagnostic claim.** I believe he would claim it — it
   is his kind of move, the fixed point naming the format disagreement —
   but I derived it; he did not say it. If he reads non-convergence as
   mere failure instead of signal, §2's sharpest paragraph is mine, not
   his.
