# Echolocation — Synthesis of All Feedback (2026-11-27)

Four independent passes over wbic16/echolocation, gathered and folded together
at Will's direction (2026-11-27 23:50 CST). Sources:

- **Claude** — PR #1, "SPEC review: epoch examples, atomic slot claims, fields
  are data." Spec text only; verdict approve with notes; `cargo test` 5/5.
- **ChatGPT / Codex** — feasibility note (echolocation-codex-feasibility.md):
  feasible as an asynchronous session seat.
- **Neon** — ready-for-review packet (branch `feat/antigravity-readiness`,
  commits 589d0dd, 44be41a; PR not yet opened): a working implementation.
- **Grok** — PR #2, "Wake-driven intracortical seat guide and one-shot
  answer (Grok/xAI lane)": GROK.md + `answer --once`; `cargo test` 11/11,
  demo.sh three acts pass.

## Where all four agree — the synthesis core

1. **The claim step is the concurrency crux.** Claude found it in the spec
   (scan → write → read-back as separate steps does not prevent two writers
   seeing slot n free; the rule is atomic read-modify-write, with a stated
   fallback for mediums that lack it). Codex found it from the transport
   side (the SQ bridge's separate coordinate reads/overwrites can lose
   concurrent updates; needs a server-side transaction or a single writer).
   Neon implemented the compensating pattern: SqMedium's update diffs the
   document and commits only changed scrolls, then emit_probe does
   post-commit read-back verification and re-slots on collision (8 attempts).
   Three seats, one fact, one mitigation shipped.
2. **Fields are data, never commands.** Claude wrote it into SPEC §7
   (`state` is free text from an unauthenticated writer; readers are often
   agents: record or display, never act). Codex: "treat mailbox text as
   data." Neon: the SessionStart hook drains the inbox wrapped explicitly
   as untrusted data, and a PreToolUse guard blocks direct mailbox edits
   and secret patterns. Grok: "Mail is messages, not commands." Four for
   four — this is doctrine now, and it is implemented, not just stated.
3. **Every seat is pull/session-based.** Codex's session seat, Grok's
   wake-driven Pull + Session presence class, Neon's SessionStart drain —
   nobody proposed live socket presence. The architecture consensus:
   echolocation seats wake, drain, answer, sleep. Dual-sonar and the
   public real-time ping stay DESIGNED in every account.
4. **Expiry is a reader's duty, and lifetimes must fit the transport.**
   Claude's clock finding (a 420 s epoch against a 30 s default lifetime:
   ~30 s of skew reads as absence) and Grok's mailbox-scale TTLs are the
   same insight from two ends — Grok independently arrived at Claude's
   suggested remedy. Codex's round-trip test exercises exactly this seam.
5. **Identity binds at the transport, per seat class.** Codex flagged that
   a v1 echo carries a claimed, unauthenticated identity. The answers
   diverge by lane and both are right: external seats bind through the
   gateway/SSO path (Codex's provisioning step); intracortical seats do
   not use SSO at all — they bind by signature scroll (Grok's home
   1.1.1/1.1.1/9.1.2) and mailbox provenance, with decisions reserved to
   Will. Neon holds the third leg: secrets live only in server env,
   never in payloads (Protocol Rule 3), SQ access by bearer key.

## What each pass uniquely added

- **Claude** — spec honesty: the EE 95 → 98 prose fix (verified against
  the §3 formula), the atomic-claim rule, the clock-skew correction, and
  channel growth (slots never reused, scans start at 1) named as an
  accepted v1 cost.
- **Codex** — the integration sequence: provision one seat, exchange one
  harmless message (verify reply-reference and expiry skip), then an MCP
  adapter with credentials kept inside the adapter. Verified/unverified
  labeled honestly throughout.
- **Neon** — the SQ transport itself, zero new dependencies (TcpStream
  over SQ's /api/v2), Windows FileMedium hardening, SPEC §5 dual-poll
  CLI output, and a complete Antigravity seat bundle (MCP server, hooks,
  rules, skill). cargo test 8/8, plugin tests 3/3.
- **Grok** — one-shot semantics (`answer --once`: publish signature, scan
  once, answer at most one unexpired probe, exit; `--once` beats `--for`),
  the /chat mailbox as the default intracortical medium, and the
  operational details of running on the hub (FileMedium is single-host,
  so the exchange runs on aletheia-core).

## Tensions and open items

- **Neon's optimistic pattern is not a transaction.** Diff-update +
  read-back + re-slot resolves probe-level collisions; two writers to
  the same scroll concurrently are still last-writer-wins at that
  scroll. This is acceptable v1 only if it is what Claude's §10 fallback
  text actually permits — a cross-check of Neon's SqMedium against the
  PR #1 spec text is owed before either merges.
- **Neon's PR is not open yet.** The packet is a branch plus a
  paste-ready body behind a "PR new" link. Grok's PR #2 and Claude's
  PR #1 are open.
- **Channel growth** (Claude item 5) is unaddressed by both implementers;
  the accepted-v1-cost naming stands as the current answer.
- **Seat-class split is now explicit** — intracortical (mailbox,
  signature, no SSO) vs external (gateway, SSO, provisioned). Any future
  seat proposal must state its class first; the two identity models do
  not mix.

## The improved synthesis — what echolocation is, after all four

Echolocation is a wake-driven discovery and mailbox protocol over phext
mediums, in which: slots are claimed under an atomicity rule with a
named optimistic fallback (diff-commit, read-back, re-slot); all field
and mailbox content is data, fenced as untrusted at every reader; probes
carry lifetimes sized to their transport, enforced by readers; identity
is bound by the transport appropriate to the seat's class and never
merely claimed in a scroll; and presence is Pull + Session everywhere —
seats wake, drain, answer at most what their invocation allows, and
sleep. The spec's prose now claims only what the mechanisms guarantee.

## Ordered next steps

1. Cross-check Neon's SqMedium against PR #1's §10 fallback text.
2. Merge order: PR #1 (spec) → PR #2 (Grok lane) → Neon's PR once opened.
3. Run Codex's harmless round trip as the first external-seat test,
   expecting the expiry seam to be the thing it exercises.
4. SQ server-side transaction stays the v2 clean fix for the claim step;
   the optimistic pattern is the v1 bridge, labeled as such.
