# Name check

Jim, 2026-12-06: "I suppose we should add a standard check for anything we
name to ensure it's not trademarked or restricted in any country. We should
also do a language analysis to ensure we don't accidentally use slurs or
something like that."

It came up when Bear Down shipped each team's fan rallying cry
([PR #1216](https://github.com/jimhillr/monorepo/pull/1216)), several of
which are registered marks (WHO DEY, SKOL; see Bear Down
[decision 0014](../../bear_down/docs/decisions/0014-team-rallying-cries.md#trademarks)).

Every name people see gets two checks before it ships: a **trademark and
restricted-name check** and a **language check**. The result is a small
record file in the project. A name that would hurt or offend users falls
under [user trust](user-trust.md) and stops the line. None of this is legal
advice; when a check finds a real conflict, Jim decides, and he decides
whether to pay for a professional clearance before a product is promoted
(gate G14 in [product-lifecycle.md](product-lifecycle.md#promotion-gates)).

## What needs a check

- **Names people see:** a product, app or project name shown to users, a
  site's title, a `<name>.jimhillr.com` subdomain or any domain, a
  mascot, and a named feature, plan or tier a user can pick.
- **Words we show as our own:** slogans, headings, chants, badges, button
  text that is a coinage rather than a plain word ("Watch", "Save" need no
  check; "Bear Down" or "WHO DEY" does).
- **Published names:** a crate, npm package, app store listing or anything
  else published under a public name.
- **Other people's marks we show**, such as team names or fan cries: the
  check records whose mark it is and how we use it (below).

Internal identifiers nobody outside the repo sees (a module, a variable, a
Worker name that only shows in a `*.workers.dev` URL we don't share) need
no check. The [naming rules](naming.md) for those still apply.

## Rules

| ID | Rule | Enforced by |
| --- | --- | --- |
| NAM-101 | A name in scope has a trademark and restricted-name check (below) before the PR that first shows it to users is approved | PR review; audit later ([issue](../../chores/issues/name-check-audit.md)) |
| NAM-102 | A name in scope has a language check (below) before that PR is approved | PR review; `chores name-check` later ([issue](../../chores/issues/name-check-command.md)) |
| NAM-103 | The checks are recorded in `<project>/docs/names/<slug>.md`, one file per name, and the PR's `## Details` links the record | PR review; audit later |
| NAM-104 | A conflict in a class we'd use, a restricted word, or any offensive meaning found means the PR gets `needs-human` and Jim decides; an offensive meaning in a language our users speak means a new name, not a waiver | PR review, [user trust](user-trust.md) rule 4 |
| NAM-105 | A name is checked again before its product's promotion review (G14), before it is used in a new country or language, and when it is renamed | Promotion review checklist |
| NAM-106 | Agents search trademark registers by hand (a browser or web search), never with scripts or bulk queries: WIPO's terms forbid automatic querying of the Global Brand Database | This page |

## Trademark and restricted-name check

Search the exact name, its plain spelling variants, how it sounds (a
phonetic or "sounds like" search where the register has one), and its
obvious translations. Focus on the classes we'd trade in: Nice classes 9
(software and apps), 35 (online services, ads), 38 (communications), 41
(entertainment, games, education) and 42 (SaaS, hosted software), plus
the class of anything we'd sell with the name on it.

| Where | Covers | Link |
| --- | --- | --- |
| USPTO trademark search | United States | <https://tmsearch.uspto.gov/> |
| EUIPO eSearch plus | European Union marks | <https://euipo.europa.eu/eSearch/> |
| TMview | National offices across Europe, the Americas and Asia-Pacific (70+ offices, including the UK, Canada, Australia, Japan and Korea) | <https://www.tmdn.org/tmview/> |
| WIPO Global Brand Database | International (Madrid) registrations and many national collections, including ones TMview lacks | <https://branddb.wipo.int/> |
| WIPO Article 6ter database | State flags, emblems, hallmarks and the names and emblems of intergovernmental organisations, which the Paris Convention bars as marks | <https://www.wipo.int/article6ter/en/> |
| A plain web search, the app stores, crates.io and npm | Unregistered (common-law) use and confusing clashes, such as an app with the same name | Any search engine, the stores |

Also rule out **restricted words** that many countries reserve by law
whatever the registers say: Olympic words and rings, the Red Cross, Red
Crescent and Red Crystal names, United Nations and other intergovernmental
names, and regulated words such as "bank", "insurance", "university",
"official" or "government" in a name that would imply we are one.

What the check decides:

- **Clear:** no live mark in our classes, no clash a user could confuse.
- **Different field:** a live mark exists in unrelated classes (a "Cookbook"
  kitchenware mark, say). Record it; the name can ship.
- **Conflict:** a live mark or well-known use in our classes, a famous mark
  in any class, or a restricted word. NAM-104: `needs-human`, and Jim
  decides.

**Other people's marks we show.** When we show a mark that is someone
else's to name the thing it names (a team, a fan cry, a product we
compare with), record whose it is and keep to nominative use: the words
only, no logo, no wordmark styling, never on merchandise, a paid feature or
our own branding, and never implying they endorse us. Bear Down
[decision 0014](../../bear_down/docs/decisions/0014-team-rallying-cries.md#trademarks)
is the worked example.

## Language check

Check what the name means, sounds like and contains in:

- **The languages our users speak:** every language the product is
  offered in or marketed to, and the languages of the countries it is
  used in most.
- **The world's most spoken languages**, at least: English, Mandarin
  Chinese, Hindi, Spanish, French, Arabic, Bengali, Portuguese, Russian,
  Urdu, Indonesian, German, Japanese, Nigerian Pidgin, Marathi, Telugu,
  Turkish, Tamil, Cantonese, Vietnamese, Wu Chinese, Tagalog, Korean,
  Persian, Hausa, Swahili, Javanese, Italian, Punjabi, Thai, Polish and
  Dutch.
- **Regional English slang**, including British, Australian, Irish, Indian
  and South African English, where everyday words can be insults (Australia's
  "bogan" is one).

For each, look for:

1. Slurs and insults against any group, and words reclaimed by a group that
   aren't ours to use.
2. Sexual, scatological, drug and violent meanings, including slang.
3. Religious terms or names that would offend when used for a product.
4. Hate symbols and codes, such as numbers and initialisms extremist groups
   use (the ADL's [Hate Symbols
   Database](https://www.adl.org/resources/hate-symbols/search) lists them).
5. The name inside other text: as a substring, run together in a domain or
   hashtag (the classic "expertsexchange"), read backwards, as initials, and
   misspelt by one letter.
6. How it sounds spoken aloud, in each of those languages.
7. Unfortunate associations: a disaster, a crime, a scandal, an extremist
   group, a medical condition, or a well-known product people would mistake
   it for.

Sources: dictionaries and Wiktionary for each language, a slang dictionary
such as Urban Dictionary, a web and image search for the name, and the
word lists `chores name-check` will scan
([issue](../../chores/issues/name-check-command.md)). An agent may rely on its own
knowledge of a language only alongside a search; say which in the record.

## The record

One file per name at `<project>/docs/names/<slug>.md`, added in the PR that
first shows the name to users:

```markdown
---
name: Bear Down
kind: slogan            # product, app, feature, slogan, domain, package, third-party
checked: 2026-12-06
checked_by: claude      # or jim
verdict: clear          # clear, different-field, conflict, third-party
---

## Trademark

Each register searched, the query, what it found (mark, owner, classes,
status) and a link to the result.

## Restricted words

None, or which and why.

## Language

Languages checked, how (search or model knowledge), and anything found.

## Verdict

One paragraph: why the name can ship, or what Jim decided (with a link to
his message or approval).
```

## Cost

$0 in money: every register above is free to search. Each check is a few
minutes of agent time per name. A paid trademark watch or a lawyer's
clearance is Jim's call at promotion (G14), costed in the promotion deck.
