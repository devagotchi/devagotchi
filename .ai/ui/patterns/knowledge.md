# Pattern: knowledge beside the product, grouped as the code is

The UI teaches while it is used: a word explains itself (**Term**), a step says why it is done
that way (**KnowledgeDrop**), and a waiting moment offers a sourced fact (**DidYouKnow**). This
page is how that help is written, kept and shown. The shared rules G1 to G14 in
[README.md](../../engine/patterns/shared-rules.md) hold here too; [ui.md](ui.md) and [api.md](../../engine/patterns/api.md) hold for its screens and
its endpoint.

## One taxonomy, everywhere

The same domain name groups everything about one subject, so a person, an AI and the screens all
find it in the same place:

| What | Where | Example (`machines`) |
|---|---|---|
| The engine | `apps/hub/src/<domain>/` (its role files: [layout.md](../../engine/patterns/layout.md)) | `apps/hub/src/machines/` |
| The screens | `apps/web/src/routes/(space)/<domain>/<tab>/` ([ui.md](ui.md) U3) | `apps/web/src/routes/(space)/machines/add/` |
| The generated client | `apps/web/src/api/generated/<domain>.ts` ([api.md](../../engine/patterns/api.md)) | `machines.ts` |
| The knowledge | ids `<domain>.<topic>.<slug>` in `content/knowledge.json` | `machines.join.one-line` |

`<domain>` is one of `knowledge::model::DOMAINS`, and a test holds that each is a folder of the
hub (`every_domain_an_entry_may_name_is_a_folder_of_the_hub`). `<topic>` is the thing within the
domain (a lease, a join, a scope); `<slug>` names the entry. Each part is `[a-z0-9-]`.

## The three kinds

| Kind | Block | Holds | Limit |
|---|---|---|---|
| `term` | `Term` (Tooltip) | `title` = the word, `text` = one sentence; no links | 160 characters |
| `drop` | `KnowledgeDrop` (Popover) | `title`, a short paragraph, up to four `refs` | 600 characters |
| `did_you_know` | `DidYouKnow` (Card) | a fact and its `source`, an https URL: unsourced facts are refused | 280 characters |

Every entry may set `level`: `start` (the default: someone doing it for the first time), `grow`
or `deep`. Longer than the limit belongs in the docs, linked from a drop's `refs`.

## Where it lives and who may change it

- **Content, not code.** `apps/site/default/content/knowledge.json` holds the built-in
  entries, keyed by id. An operator's site directory may hold its own `content/knowledge.json`:
  it merges entry by entry, so a site adds an entry or replaces one by giving its id, and keeps
  every other built-in one.
- **Checked when the site is read.** `knowledge::service::check` refuses a bad id, an unknown
  domain, a missing title, a text over its kind's limit, a link in a term, an unsafe href or an
  unsourced fact, with the id and the reason; the hub does not start on a bad site.
- **No brand in the words.** The built-in entries say "this hub" and "the program", never the
  product's name: a white-labelled site must not show it (`site/tests/mod.rs`, `assert_no_brand`).
- **One endpoint.** `GET /api/v1/knowledge` (`knowledge_list`) answers every entry with its id
  split into `domain` and `topic`; it is public content, cached five minutes.

## Showing it on a screen

1. Name the entries in the route's `content.ts`, under `knowledge` (ids, and the words around
   them: "Words here:", the facts' heading, "Source", "Another").
2. The page loads `loadKnowledge()` (`apps/web/src/api/knowledge.ts`) on mount and passes the result to
   its view as `knowledge`; the view's default is `NO_KNOWLEDGE`.
3. The view looks entries up with `knowledge.term(id)`, `knowledge.drop(id)` and
   `knowledge.facts(...domains)`, and shows each block only when its entry is there.
4. Knowledge is help, never part of the task: with none (the hub did not answer, the site has no
   such entry) the screen works exactly as before, and its test says so.
5. Its stories and tests use the built-in entries as `knowledge_list` answers them (`fixtures.ts`).

Exemplar: `apps/web/src/routes/(space)/machines/add/` (two terms, why one line is enough, facts while
waiting), its `fixtures.ts`, and the tests "explains its words…", "offers a sourced fact…" and
"works the same with no knowledge…".

## Writing an entry

- Plain words, for someone doing this for the first time; the practice first, the jargon after.
- A drop says what happens, why good teams do it that way, and what it means for the person now.
- A fact is true of its source as the source says it: quote the claim's strength, not a stronger
  one. Read the source before citing it.
- One entry, one idea. Two ideas are two entries.

## Anti-patterns

- Help text written in a component or a route's `content.ts` instead of an entry.
- An id whose domain is not where the subject's code lives.
- A Tooltip that is the only place something the person needs is said.
- A fact with no source, or a source that does not say it.
- A screen that waits for knowledge before it works.
