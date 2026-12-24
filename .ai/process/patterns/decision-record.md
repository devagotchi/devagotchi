# Pattern: a decision record

How a decision record (ADR) is read before a change and how one is written. The operator's words,
2026-12-23: "an ADR should be be fully read and strictly authored with a dedicated skill that can
trigger" (POA&M 265). The skill `write-a-decision-record` is this page, copied by `bebop map` into
`.claude/skills/` and `.agents/skills/`; edit this page, never the copies.

## Read before you change

1. **Find the records that govern the code.** The card of the code's category
   (`.ai/<category>/README.md`; [the taxonomy](../../taxonomy.toml) says which category a folder
   is) lists its records with the one sentence each decides, and the records that hold in every
   category. [`.ai/README.md`](../../README.md) lists every record by number.
2. **Read each one whole**, its amendments included, not its `decides` line alone. An accepted
   record binds: a change that contradicts it waits for a new record the operator accepts. A
   point marked "proposed, enforced pending the operator's word" is followed, and said to be.
3. **A pattern that contradicts an accepted record is the wrong one** (ADR 0025 point 1): it
   changes in the commit that accepts the record.

## When a record is written

A choice that is hard to reverse, crosses a boundary, or that the operator asked to have decided.
How code is written today is a pattern (`patterns/`); the steps of a piece of work are a plan
(`plans/`); what is next is the [work order](../../poam.md).

## Its file

- **Where:** `.ai/<category>/decisions/`, in the category that owns its subject; one that holds
  in every category still lives in the one that owns its subject and says `categories: [every]`.
- **Its number:** the next one after the highest under `.ai/*/decisions/`, once across every
  category, never reused (ADR 0009 point 2).
- **Its name:** `NNNN-<what-was-decided>.md`, lowercase words joined by hyphens, read as a
  sentence: `0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md`.
- **Its front matter**, checked by bebop (`docs.decision-records`):

  ```yaml
  ---
  status: proposed
  categories: [deployment]
  decides: One sentence that says what is decided; the category's card shows it.
  date: YYYY-MM-DD
  ---
  ```

  `status` is one of `proposed`, `accepted`, `rejected`, `deprecated`, `superseded`. A record that
  replaces another says `supersedes: "NNNN"`; one that changes part of another says so in its
  context, and the other gains `amended-by: "NNNN"`.
- **Its title:** `# ADR NNNN: <the decision, as a sentence>`.

## Its sections, in this order

The shape of [MADR 4.0](https://adr.github.io/madr/), as ADRs 0021 to 0024 and 0027 to 0033 have
it. Each is a `##` heading in exactly these words, and what goes inside one is `###` or lower.
Every section is there in every record, except the two marked as appearing only when they
apply; after the last come only amendments:

1. **Context and problem statement:** what is true today, read from the code (name the commit and
   the date), and the operator's own words, quoted with their date.
2. **Decision drivers:** the forces the decision answers, one line each.
3. **Decision:** numbered points, each one a rule a test or a check can hold.
4. **Considered options:** each option, what it costs, and why it was or was not taken; the
   practice of real projects, cited.
5. **Consequences:** what gets better, what gets worse, what moves.
6. **Confirmation:** a table, `Rule | State | Holds`: each test or bebop rule that keeps a point,
   whether it is `new` or exists, and the point it holds (ADR 0025 point 4).
7. **The work it creates:** the work, proposed as POA&M items; they are numbered when they are
   added to the POA&M (ADR 0025 point 6).
8. **For the operator to decide** (only when a choice is open): each open choice, with the answer
   recommended.
9. **Accepted with** (only once accepted): whose words accepted it, quoted with their date, and the
   answer taken to each open choice.
10. **Sources:** each page read, with the date it was read.

## Who accepts it

Only the operator's own words accept a record: quoted, with their date, under *Accepted with*.
Words that accepted another record do not carry over, and a model's judgement accepts nothing.
Until then it is `proposed`. A choice the words did not make is written "proposed, for the
operator to confirm or reverse", and stays so in the accepted record (as ADR 0034 does).

## Changing one

An accepted record's words change in three ways only: an amendment under its own dated heading
(`## Amendment, YYYY-MM-DD: <what changed>`, quoting the operator), a dated redaction of a private
name, or a new record that supersedes it, whose number the old one's front matter then names in
`superseded-by: "NNNN"` with `status: superseded`. Its front matter and the targets of its links
are routing: they follow the files (ADR 0034 point 9).

The records before ADR 0035 have several shapes: *Authority and scope*, *Decision*,
*Consequences* (0001 to 0008); shorter MADR shapes without drivers or confirmation (0009 to
0019); and 0020, 0025 and 0034 their own. They are not rewritten (ADR 0034 point 9); they are read the same way.
From ADR 0035 on, bebop holds a record to the sections above (POA&M 265; proposed, enforced
pending the operator's word).

## After writing it

1. `cargo run -p devagotchi-bebop -- map`: the category's card, its skill and `.ai/README.md`
   list it.
2. `cargo run -p devagotchi-bebop -- check --all`: its name, front matter, title, sections,
   links and mentions.
3. Commit it with the POA&M items it proposes and any pattern it changes. This repository is
   public: no private repository, path, server name or address outside the documentation ranges.
