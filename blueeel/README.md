# Blue Eel

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/blueeel.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

## blueeel

The start of a reading education app, built with Dioxus. Today it is one
welcome page that says what Blue Eel is for and links to outside reading
support. Lessons, accounts and progress tracking aren't built yet, and the
app isn't deployed anywhere.

Looking for the live Blue Eel letter and word tracing app? It is
[sparkhill/blue_eel](../sparkhill/blue_eel/README.md).

## User guide

How to run the app and find your way around it: [docs/user/README.md](docs/user/README.md).

## About

Blue Eel is inspired by the mission of blue.eel.education to help everyone
develop strong reading skills. What ships today:

- A welcome page with About and Lessons sections the header links jump to
- Links to the International Dyslexia Association and CHADD

## Planned lessons

None of these exist yet. The page's Lessons section names them as the
areas the lessons will cover:

- **Phonological Awareness**: recognizing and manipulating sounds in words
- **Reading Comprehension**: strategies for understanding written text
- **Fluency Building**: reading smoothly and with expression
- **Vocabulary Development**: learning new words

What `blueeel` becomes is an open question for Jim
([issues/decide-blueeel-future.md](issues/decide-blueeel-future.md)).

## Technology

Built with:
- [Dioxus](https://dioxuslabs.com/) 0.6 - A React-like framework for Rust
- Rust Edition 2024

## Building

Install the tools with `mise install`, then:

```bash
mise run dev    # serve the page at http://localhost:8080
mise run test   # the render tests
mise run ci     # format, lint, build and test
```

## Who it's for

When the lessons exist, Blue Eel is meant for:
- Students working to improve reading skills
- Individuals with dyslexia or other reading challenges
- Anyone looking to enhance their reading abilities
- Parents and educators supporting readers

## License

See LICENSE.md in the repository root.
