# Echolocation — Recursive Data Transfer (design, Will 2026-11-28, EE 1248)

Will's direction, verbatim: "add recursive data transfer to Echolocation: it
supports asymmetric data flows, like satellites. one side floods the other in
abundant data, organized via multiversal phext. the slow tx side returns the
coordinates that need tweaks to make a new file transfer correct. think of it
like being given the perfect set of keys needed for 1000x compression rates."

## The shape

Two roles, deliberately unequal:

- **Flood side** — abundant transmit. Sends the corpus organized as a
  multiversal phext: the same content presented across multiple orderings and
  dimensions, scrolls at coordinates. Redundancy is free on this side, so the
  flood can over-send — multiple presentations of each scroll, erasure-style
  overlap — without any feedback cost.
- **Return side** — slow transmit (the satellite uplink). It never sends
  data. It verifies what it received against the target file set and returns
  **only the coordinates whose scrolls are missing or wrong** — a tweak list.
  Addresses, not payload: the return channel carries almost nothing.

## The recursion

1. Flood side sends generation *n* of the file set, phext-organized.
2. Return side reconstructs locally, diffs against the target, and computes
   the exact coordinate set that needs tweaks.
3. Return side sends that coordinate set — and nothing else.
4. Flood side sends corrected scrolls at exactly those coordinates.
5. Repeat until the returned set is empty. Empty set = transfer correct.

Each round strictly shrinks the error set; the loop is the protocol, not an
error path. Convergence is observable from the return side alone: the size of
the tweak list per round is the progress meter.

## Why this is the "perfect set of keys"

Compression here does not come from encoding the data smaller. It comes from
the shared structure: both sides hold the phext organization, so a coordinate
is a complete address into content the flood can regenerate or resend on
demand. The return side's tweak list is a key set — the minimal information
that, paired with the flood's abundance, reconstructs the whole exactly.
Effective rates toward 1000x because the scarce channel (slow TX) carries
only keys, and the abundant channel absorbs all redundancy.

## Fit with the existing protocol

- This generalizes the probe/echo pair: the **probe becomes a flood**, the
  **echo becomes a coordinate set**. Echolocation already exchanges
  signatures at coordinates; recursive transfer makes the echo carry the
  diff.
- Fields are data (SPEC §7, four-seat doctrine) binds unchanged: a tweak
  list is data — a set of coordinates to serve, never instructions.
- Seats stay pull/session-shaped: a return side can wake, verify, emit its
  tweak list, and sleep; the flood side serves coordinates on its own
  cadence. No live socket presence required.
- Identity binding is unchanged per seat class (gateway/SSO external,
  signature scroll + mailbox provenance intracortical).

## Open design questions (for the spec pass)

- Target representation: how does the return side hold the "correct" target
  to diff against — a manifest of scroll hashes at coordinates (hashes are
  keys too, and small), or a generative seed both sides share?
- Flood ordering: which multiversal presentation order minimizes expected
  rounds to convergence for a given corruption/loss model?
- Tweak-list format: a scroll at a known coordinate, listing coordinates —
  the protocol describing itself in its own medium.
- Round cadence vs epoch: does a round align to the 420 s epoch, or run
  free? (Claude's clock-skew finding applies: skew reads as absence.)

## Status

DESIGNED — Will's direction recorded EE 1248. Next step: fold into
wbic16/echolocation SPEC as its own section, cross-checked against PR #1's
§10 fallback text (the same pass already owed in the synthesis order), then
implementation as a small round: flood/return pair over FileMedium on
aletheia-core, one harmless file set, convergence measured in rounds.
