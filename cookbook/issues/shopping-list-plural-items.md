---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

The shopping list sums ingredients by their exact item words, so a singular and a plural of the same thing land on two lines: week 51 shows "2 yellow onion" and "2 yellow onions", and counts print as "2 lemon" or "2 cucumber". Teach `core::shopping::parse_ingredient` to fold an item to its singular for the sum (onions, tomatoes, potatoes, lemons, carrots) and print the plural when the count is more than one, with a test for each. Found while writing week 51's recipes.
