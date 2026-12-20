# Places

The adventure map's places, kept as files until the app exists
([files before databases](../../AGENTS.md)). One TOML file per area or
group of places (`chicago.toml`, `road-trip-2027.toml`), so parallel
changes rarely touch the same file. No places yet: add the first file
when Jim names some.

Keep personal data out of the repo: use first names or initials in
`who`, never a home address as a place, and never a private album's
share link (see [the album issue](../issues/keep-album-links-private.md)).

## Format

Each file has a `[group]` table (its `name`, who added it as `added_by`,
and the date as `added`) and one `[[place]]` table per place:

| Field | Meaning |
| --- | --- |
| `name` | What you call the place. |
| `lat`, `lon` | Where it is, in decimal degrees (WGS 84). |
| `address` | Optional, for a public place: the street address or town. |
| `todo` | The fun things to do there, as a list of short phrases. |
| `note` | Anything worth knowing (opening season, booking, ages). |
| `status` | `want` until someone goes, then `been`. |

Each visit is a `[[place.visit]]` table under its place:

| Field | Meaning |
| --- | --- |
| `date` | The day you went (`2026-07-04`); add `until` for a trip of several days. |
| `who` | Who went, as a list of first names. |
| `album` | Optional link to the photo album. Public albums only until the album issue is settled. |
| `did` | Which of the place's `todo` items you did. |
| `note` | How it went. |

## Example

```toml
[group]
name = "Example"
added_by = "jim"
added = "2026-12-20"

[[place]]
name = "A state park"
lat = 41.0
lon = -88.0
todo = ["hike the canyon trail", "picnic by the falls"]
status = "been"

[[place.visit]]
date = "2026-07-04"
who = ["Jim"]
did = ["hike the canyon trail"]
note = "Falls were dry in July; go in spring."
```
